use std::collections::HashSet;
use std::sync::Mutex;

use chrono::{DateTime, Utc};

use super::*;

/// What the fake database holds once transactions have committed.
#[derive(Default)]
struct Ledger {
    consumed: HashSet<Uuid>,
    effects: Vec<Uuid>,
}

#[derive(Clone, Copy)]
enum Effect {
    Works,
    FailsNow,
    NeverWorks,
}

struct FakeStore {
    ledger: Arc<Mutex<Ledger>>,
    effect: Effect,
}

struct FakeDelivery {
    ledger: Arc<Mutex<Ledger>>,
    effect: Effect,
    claimed: Option<Uuid>,
    applied: Vec<Uuid>,
}

fn poisoned() -> {{CONSUMER_NAME}}Error {
    {{CONSUMER_NAME}}Error::Retry("the fake ledger is poisoned".to_string())
}

#[async_trait]
impl {{CONSUMER_NAME}}Store for FakeStore {
    async fn begin(&self) -> Result<Box<dyn {{CONSUMER_NAME}}Delivery>, {{CONSUMER_NAME}}Error> {
        Ok(Box::new(FakeDelivery {
            ledger: self.ledger.clone(),
            effect: self.effect,
            claimed: None,
            applied: Vec::new(),
        }))
    }
}

#[async_trait]
impl {{CONSUMER_NAME}}Delivery for FakeDelivery {
    async fn claim(&mut self, event_id: Uuid) -> Result<bool, {{CONSUMER_NAME}}Error> {
        let ledger = self.ledger.lock().map_err(|_| poisoned())?;
        if ledger.consumed.contains(&event_id) {
            return Ok(false);
        }
        self.claimed = Some(event_id);
        Ok(true)
    }

    async fn apply(&mut self, event: &{{EVENT_NAME}}) -> Result<(), {{CONSUMER_NAME}}Error> {
        match self.effect {
            Effect::Works => {
                self.applied.push(event.event_id);
                Ok(())
            }
            Effect::FailsNow => Err({{CONSUMER_NAME}}Error::Retry("the store is down".to_string())),
            Effect::NeverWorks => Err({{CONSUMER_NAME}}Error::Rejected("a payload that makes no sense".to_string())),
        }
    }

    async fn commit(self: Box<Self>) -> Result<(), {{CONSUMER_NAME}}Error> {
        let mut ledger = self.ledger.lock().map_err(|_| poisoned())?;
        ledger.consumed.extend(self.claimed);
        ledger.effects.extend(self.applied.iter().copied());
        Ok(())
    }
}

fn event(id: u128) -> {{EVENT_NAME}} {
    {{EVENT_NAME}}::new(
        Uuid::from_u128(id),
        DateTime::<Utc>::UNIX_EPOCH,
        Uuid::from_u128(99),
    )
}

fn consumer(effect: Effect, ledger: &Arc<Mutex<Ledger>>) -> {{CONSUMER_NAME}}Consumer {
    {{CONSUMER_NAME}}Consumer::new(Arc::new(FakeStore {
        ledger: ledger.clone(),
        effect,
    }))
}

fn effects(ledger: &Arc<Mutex<Ledger>>) -> usize {
    ledger.lock().map_or(usize::MAX, |l| l.effects.len())
}

#[tokio::test]
async fn the_first_delivery_applies_the_effect_and_commits_the_claim() {
    let ledger = Arc::default();
    let handled = consumer(Effect::Works, &ledger).handle(&event(1)).await;
    assert_eq!(handled, Ok(Handled::Applied));
    assert_eq!(effects(&ledger), 1);
    assert!(ledger.lock().is_ok_and(|l| l.consumed.contains(&Uuid::from_u128(1))));
}

#[tokio::test]
async fn a_redelivery_applies_nothing() {
    let ledger = Arc::default();
    let consumer = consumer(Effect::Works, &ledger);
    assert_eq!(consumer.handle(&event(1)).await, Ok(Handled::Applied));
    assert_eq!(consumer.handle(&event(1)).await, Ok(Handled::Duplicate));
    assert_eq!(effects(&ledger), 1, "the effect happened once");
}

#[tokio::test]
async fn two_different_events_each_apply_once() {
    let ledger = Arc::default();
    let consumer = consumer(Effect::Works, &ledger);
    assert_eq!(consumer.handle(&event(1)).await, Ok(Handled::Applied));
    assert_eq!(consumer.handle(&event(2)).await, Ok(Handled::Applied));
    assert_eq!(effects(&ledger), 2);
}

#[tokio::test]
async fn a_failed_effect_keeps_neither_the_effect_nor_the_claim_so_the_next_delivery_tries_again() {
    let ledger = Arc::default();
    let failed = consumer(Effect::FailsNow, &ledger).handle(&event(1)).await;
    assert_eq!(failed, Err({{CONSUMER_NAME}}Error::Retry("the store is down".to_string())));
    assert_eq!(effects(&ledger), 0);
    assert!(ledger.lock().is_ok_and(|l| l.consumed.is_empty()), "the claim rolled back");

    let retried = consumer(Effect::Works, &ledger).handle(&event(1)).await;
    assert_eq!(retried, Ok(Handled::Applied));
}

#[tokio::test]
async fn an_event_that_can_never_be_applied_is_rejected_not_answered_as_a_success() {
    let ledger = Arc::default();
    let handled = consumer(Effect::NeverWorks, &ledger).handle(&event(1)).await;
    assert!(matches!(handled, Err({{CONSUMER_NAME}}Error::Rejected(_))));
    assert_eq!(effects(&ledger), 0);
}
