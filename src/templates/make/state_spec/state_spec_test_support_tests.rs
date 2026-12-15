use super::*;

/// A list-format hook file: one machine with every transition spelling the grammar allows.
const LIST_FORMAT: &str = r"
name: order_rules
model: Order
state_machines:
  - entity: Order
    field: status
    initial: draft
    states: [draft, placed, paid, cancelled]
    transitions:
      - { from: draft, to: placed, on: place, roles: [buyer] }
      - { from: [placed, draft], to: cancelled, name: cancel }
      - { from: placed, to: paid, event: pay }
      - { to: cancelled, on: void }
";

/// A map-format hook file: the file's own `states:` block, states as a map with an initial mark,
/// transitions keyed by verb, and a move from no state.
const MAP_FORMAT: &str = r"
name: Ticket
states:
  field: state
  values:
    open: { initial: true }
    closed: {}
  transitions:
    open_it: { from: null, to: open }
    close: { from: open, to: closed, roles: [agent, owner] }
";

fn edge(from: &str, to: &str, on: &str) -> (String, String, String) {
    (from.to_string(), to.to_string(), on.to_string())
}

fn edges(m: &Machine) -> BTreeSet<(String, String, String)> {
    m.edges
        .iter()
        .map(|e| (e.from.clone(), e.to.clone(), e.on.clone()))
        .collect()
}

#[test]
fn a_list_format_machine_reads_every_transition_spelling() {
    let m = Machine::parse("orders.hook.yaml", LIST_FORMAT, "Order", "status");
    assert_eq!(m.initial, "draft");
    assert_eq!(
        m.state_names().collect::<Vec<_>>(),
        ["draft", "placed", "paid", "cancelled"]
    );
    assert_eq!(
        edges(&m),
        BTreeSet::from([
            edge("draft", "placed", "place"),
            edge("placed", "cancelled", "cancel"),
            edge("draft", "cancelled", "cancel"),
            edge("placed", "paid", "pay"),
            edge(ANY_STATE, "cancelled", "void"),
        ])
    );
    assert!(m.has_edge("draft", "placed", "place"));
    assert!(!m.has_edge("draft", "placed", "cancel"), "the verb matters");
    let place = m
        .edges
        .iter()
        .find(|e| e.on == "place")
        .map(|e| e.roles.clone());
    assert_eq!(place, Some(vec!["buyer".to_string()]));
}

#[test]
fn a_move_from_any_state_leaves_every_state() {
    let m = Machine::parse("orders.hook.yaml", LIST_FORMAT, "Order", "status");
    assert!(m.allows("paid", "cancelled"), "void leaves any state");
    assert!(!m.allows("paid", "placed"));
    assert!(m.terminal_states().is_empty(), "every state can be voided");
    assert_eq!(
        m.reachable(),
        BTreeSet::from(["draft", "placed", "paid", "cancelled"])
    );
}

#[test]
fn a_map_format_block_reads_its_initial_mark_keyed_verbs_and_a_move_from_no_state() {
    let m = Machine::parse("ticket.hook.yaml", MAP_FORMAT, "Ticket", "state");
    assert_eq!(m.initial, "open", "named by `initial: true` on the state");
    assert_eq!(
        edges(&m),
        BTreeSet::from([
            edge(NULL_STATE, "open", "open_it"),
            edge("open", "closed", "close")
        ])
    );
    assert_eq!(m.terminal_states(), BTreeSet::from(["closed"]));
    assert_eq!(
        m.pairs(),
        BTreeSet::from([
            (NULL_STATE.to_string(), "open".to_string()),
            ("open".to_string(), "closed".to_string()),
        ])
    );
}

#[test]
#[should_panic(expected = "declares no machine for Order.state")]
fn a_machine_the_file_does_not_declare_is_named_in_the_failure() {
    let _ = Machine::parse("orders.hook.yaml", LIST_FORMAT, "Order", "state");
}

#[test]
#[should_panic(expected = "names an undeclared state")]
fn a_move_to_an_undeclared_state_fails_before_the_spec_is_trusted() {
    let broken = LIST_FORMAT.replace("to: paid", "to: shipped");
    let _ = Machine::parse("orders.hook.yaml", &broken, "Order", "status");
}

#[test]
#[should_panic(expected = "a state is declared twice")]
fn a_state_declared_twice_fails() {
    let broken = LIST_FORMAT.replace(
        "[draft, placed, paid, cancelled]",
        "[draft, placed, paid, paid, cancelled]",
    );
    let _ = Machine::parse("orders.hook.yaml", &broken, "Order", "status");
}

/// Two machines on one table, as the transition-check migration writes them.
const TRIGGER: &str = r#"
CREATE OR REPLACE FUNCTION app.orders_status_transition_check() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    IF NEW."status" IS DISTINCT FROM OLD."status" AND NOT (
           (COALESCE(OLD."status"::text, ''), COALESCE(NEW."status"::text, '')) IN (('draft', 'placed'), ('placed', 'paid'), ('', 'draft'))
           OR COALESCE(NEW."status"::text, '') IN ('cancelled')
       ) THEN
        RAISE EXCEPTION 'state_transition_not_declared: orders.status % -> %', OLD."status", NEW."status";
    END IF;
    RETURN NEW;
END $$;

CREATE OR REPLACE FUNCTION app.orders_payment_transition_check() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    IF NEW."payment" IS DISTINCT FROM OLD."payment" AND NOT (
           COALESCE(NEW."payment"::text, '') IN ('refunded', 'it''s')
       ) THEN
        RAISE EXCEPTION 'state_transition_not_declared: orders.payment % -> %', OLD."payment", NEW."payment";
    END IF;
    RETURN NEW;
END $$;
"#;

fn pair(from: &str, to: &str) -> (String, String) {
    (from.to_string(), to.to_string())
}

#[test]
fn the_trigger_pairs_are_read_per_field_with_moves_from_any_and_from_no_state() {
    assert_eq!(
        pairs_in(
            "1_state_transition_check_orders_a.up.sql",
            TRIGGER,
            "status"
        ),
        BTreeSet::from([
            pair("draft", "placed"),
            pair("placed", "paid"),
            pair(NULL_STATE, "draft"),
            pair(ANY_STATE, "cancelled"),
        ])
    );
    assert_eq!(
        pairs_in(
            "1_state_transition_check_orders_a.up.sql",
            TRIGGER,
            "payment"
        ),
        BTreeSet::from([pair(ANY_STATE, "refunded"), pair(ANY_STATE, "it's")]),
        "a machine with only moves from any state, a doubled quote read as one"
    );
}

#[test]
fn a_function_is_cut_from_its_name_to_the_dollar_quote_that_closes_it() {
    let body = function_in("m.up.sql", TRIGGER, "app.orders_payment_transition_check");
    assert!(body.contains("NEW.\"payment\""), "{body}");
    assert!(
        !body.contains("status"),
        "the cut stops at its own closing quote: {body}"
    );
    let tagged = "CREATE FUNCTION s.f() RETURNS void AS $fn$ SELECT '$'; $fn$;";
    assert!(function_in("m.up.sql", tagged, "s.f").ends_with("SELECT '$'; "));
}
