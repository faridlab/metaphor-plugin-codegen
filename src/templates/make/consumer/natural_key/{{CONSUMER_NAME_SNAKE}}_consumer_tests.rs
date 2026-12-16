use std::collections::HashSet;
use std::sync::Mutex;

use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::*;

/// What the fake database holds: the natural keys written so far, one row per key.
#[derive(Default)]
struct Table {
    keys: HashSet<String>,
}

#[derive(Clone, Copy)]
enum Behaviour {
    Works,
    DatabaseDown,
    NeverWorks,
}

struct FakeEffect {
    table: Arc<Mutex<Table>>,
    behaviour: Behaviour,
}

/// The natural key of an event: what it says besides its own id and its time. Replace it with
/// the columns of the key the consumer was made with.
fn natural_key(event: &{{EVENT_NAME}}) -> String {
    let mut fields = serde_json::to_value(event).unwrap_or(serde_json::Value::Null);
    if let Some(object) = fields.as_object_mut() {
        object.remove("event_id");
        object.remove("occurred_at");
    }
    fields.to_string()
}

#[async_trait]
impl {{CONSUMER_NAME}}Effect for FakeEffect {
    async fn apply(&self, event: &{{EVENT_NAME}}) -> Result<Handled, DeliveryError> {
        match self.behaviour {
            Behaviour::Works => {
                let mut table = self
                    .table
                    .lock()
                    .map_err(|poisoned| DeliveryError::Retry(poisoned.to_string()))?;
                // One all-or-none insert under a unique key: a key that is there writes nothing.
                if table.keys.insert(natural_key(event)) {
                    Ok(Handled::Applied)
                } else {
                    Ok(Handled::Duplicate)
                }
            }
            Behaviour::DatabaseDown => {
                Err(DeliveryError::Retry("the database is down".to_string()))
            }
            Behaviour::NeverWorks => Err(DeliveryError::Rejected(
                "a payload that makes no sense".to_string(),
            )),
        }
    }
}

/// An event with its own id, about the subject `subject` (the natural key).
fn event(id: u128, subject: u128) -> {{EVENT_NAME}} {
    {{EVENT_NAME}}::new(
        Uuid::from_u128(id),
        DateTime::<Utc>::UNIX_EPOCH,
        Uuid::from_u128(subject),
    )
}

fn consumer(behaviour: Behaviour, table: &Arc<Mutex<Table>>) -> {{CONSUMER_NAME}}Consumer {
    {{CONSUMER_NAME}}Consumer::new(Arc::new(FakeEffect {
        table: table.clone(),
        behaviour,
    }))
}

fn rows(table: &Arc<Mutex<Table>>) -> usize {
    table.lock().map_or(usize::MAX, |t| t.keys.len())
}

#[tokio::test]
async fn the_first_delivery_writes_the_effect() {
    let table = Arc::default();
    let handled = consumer(Behaviour::Works, &table)
        .handle(&event(1, 99))
        .await;
    assert_eq!(handled, Ok(Handled::Applied));
    assert_eq!(rows(&table), 1);
}

#[tokio::test]
async fn a_redelivery_writes_nothing() {
    let table = Arc::default();
    let consumer = consumer(Behaviour::Works, &table);
    assert_eq!(consumer.handle(&event(1, 99)).await, Ok(Handled::Applied));
    assert_eq!(consumer.handle(&event(1, 99)).await, Ok(Handled::Duplicate));
    assert_eq!(rows(&table), 1, "the effect was written once");
}

#[tokio::test]
async fn another_event_for_the_same_natural_key_writes_nothing() {
    let table = Arc::default();
    let consumer = consumer(Behaviour::Works, &table);
    assert_eq!(consumer.handle(&event(1, 99)).await, Ok(Handled::Applied));
    // Once-only comes from the key, not from the event's id: a new id for the same subject finds
    // the key there.
    assert_eq!(consumer.handle(&event(2, 99)).await, Ok(Handled::Duplicate));
    assert_eq!(rows(&table), 1);
}

#[tokio::test]
async fn events_for_different_natural_keys_each_write_once() {
    let table = Arc::default();
    let consumer = consumer(Behaviour::Works, &table);
    assert_eq!(consumer.handle(&event(1, 98)).await, Ok(Handled::Applied));
    assert_eq!(consumer.handle(&event(2, 99)).await, Ok(Handled::Applied));
    assert_eq!(rows(&table), 2);
}

#[tokio::test]
async fn a_database_that_cannot_answer_keeps_nothing_and_asks_for_a_retry() {
    let table = Arc::default();
    let failed = consumer(Behaviour::DatabaseDown, &table)
        .handle(&event(1, 99))
        .await;
    assert_eq!(
        failed,
        Err(DeliveryError::Retry("the database is down".to_string()))
    );
    assert_eq!(rows(&table), 0);

    let retried = consumer(Behaviour::Works, &table)
        .handle(&event(1, 99))
        .await;
    assert_eq!(retried, Ok(Handled::Applied), "the next delivery writes it");
}

#[tokio::test]
async fn an_event_that_can_never_be_written_is_rejected_not_answered_as_a_success() {
    let table = Arc::default();
    let handled = consumer(Behaviour::NeverWorks, &table)
        .handle(&event(1, 99))
        .await;
    assert!(matches!(handled, Err(DeliveryError::Rejected(_))));
    assert_eq!(rows(&table), 0);
}
