//! PHP `AppServiceProvider`'s model listeners: every write of a CRM record or quote, wherever it comes from (forms,
//! CSV import, merge, lead convert, web forms, console commands, the API), queues the workflow rules and tells the
//! webhooks. Soft deletes are updates of `deleted_at` here, and count as `deleted`.

use laravel::event::{Dispatcher, Event};
use laravel::model::{Created, Updated};

use crate::crm::workflows::{self, Watched};
use crate::crm::{RecordType, webhooks};
use crate::models::{Account, Contact, Contract, Deal, Lead, Quote, SupportCase};

pub fn register(events: &mut Dispatcher) {
    watch::<Account>(events);
    watch::<Contact>(events);
    watch::<Lead>(events);
    watch::<Deal>(events);
    watch::<SupportCase>(events);
    watch::<Contract>(events);
    watch::<Quote>(events);
}

fn watch<M: Watched>(events: &mut Dispatcher) {
    events
        .listen_at_dispatch(note_created::<M>)
        .listen_at_dispatch(note_updated::<M>)
        .listen(created::<M>)
        .listen(updated::<M>);
}

async fn note_created<M: Watched>(event: Event<Created<M>>) {
    workflows::queue(M::MODULE, event.model.key(), "created", []);
}

async fn note_updated<M: Watched>(event: Event<Updated<M>>) {
    if !is_delete(&event) {
        let changed = event.changes.columns().map(str::to_owned);
        workflows::queue(M::MODULE, event.model.key(), "updated", changed);
    }
}

async fn created<M: Watched>(event: Event<Created<M>>) {
    tell_webhooks(&event.model, "created").await;
    workflows::flush(M::MODULE, event.model.key()).await;
}

async fn updated<M: Watched>(event: Event<Updated<M>>) {
    if is_delete(&event) {
        tell_webhooks(&event.model, "deleted").await;
    } else {
        tell_webhooks(&event.model, "updated").await;
        workflows::flush(M::MODULE, event.model.key()).await;
    }
}

/// Records are only ever soft deleted, and nothing restores them, so a change of `deleted_at` is a delete.
fn is_delete<M: Watched>(event: &Updated<M>) -> bool {
    event.changes.columns().any(|column| column == "deleted_at")
}

async fn tell_webhooks<M: Watched>(record: &M, action: &str) {
    if let Some(kind) = RecordType::parse(M::MODULE)
        && let Err(error) = webhooks::dispatch_for(kind, record, action).await
    {
        laravel::report(error);
    }
}

/// For writes made with bulk queries (which fire no model events): tell the webhooks and, unless it was a delete,
/// run the workflow rules. `changed` lists the columns an update changed.
pub async fn written(kind: RecordType, id: u64, action: &str, changed: &[String]) {
    let result = async || -> laravel::Result<()> {
        let Some(subject) = workflows::Subject::load(kind.alias(), id).await? else {
            return Ok(());
        };
        webhooks::dispatch_for(kind, &subject.to_json()?, action).await?;
        if action != "deleted" {
            workflows::run(kind.alias(), id, action, changed).await?;
        }
        Ok(())
    };
    if let Err(error) = result().await {
        laravel::report(error);
    }
}
