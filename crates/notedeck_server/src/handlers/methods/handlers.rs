use std::sync::Arc;
use nostrdb::{Transaction, Filter};
use tracing::error;

use crate::models::{
    AppState, NostrEvent, ProfilePointer, Features, Subscription,
    AddParams, EventParams, ReplaceableParams, CountParams, LookupParams, SubscribeParams,
};

/// Add an event to the database
pub async fn handle_add(
    state: &Arc<AppState>,
    params: AddParams,
) -> Result<bool, Box<dyn std::error::Error>> {
    let _txn = Transaction::new(&state.ndb)?;

    // Convert NostrEvent to nostrdb::Note using NoteBuilder
    let _event_id = hex::decode(&params.event.id)?;
    let pubkey_vec = hex::decode(&params.event.pubkey)?;
    let sig_vec = hex::decode(&params.event.sig)?;
    let pubkey: [u8; 32] = pubkey_vec.try_into().map_err(|_| "Invalid pubkey length")?;
    let sig: [u8; 32] = sig_vec.try_into().map_err(|_| "Invalid sig length")?;

    let mut builder = nostrdb::NoteBuilder::new()
        .content(&params.event.content)
        .kind(params.event.kind as u32)
        .pubkey(&pubkey);

    // Add tags
    for tag in &params.event.tags {
        builder = builder.start_tag();
        for item in tag {
            builder = builder.tag_str(item);
        }
    }

    let _note = builder.sign(&sig).build()
        .ok_or("Failed to build note")?;

    // Process the event
    let event_json = serde_json::to_string(&params.event)?;
    match state.ndb.process_event_with(
        &event_json,
        nostrdb::IngestMetadata::new().client(true),
    ) {
        Ok(_) => Ok(true),
        Err(e) => {
            error!("Failed to process event: {}", e);
            Ok(false)
        }
    }
}

/// Get a single event by ID
pub async fn handle_event(
    state: &Arc<AppState>,
    params: EventParams,
) -> Result<Option<NostrEvent>, Box<dyn std::error::Error>> {
    let txn = Transaction::new(&state.ndb)?;

    let event_id_vec = hex::decode(&params.id)?;
    let event_id: [u8; 32] = event_id_vec.try_into().map_err(|_| "Invalid event id length")?;

    let note_result = state.ndb.get_note_by_id(&txn, &event_id);
    match note_result {
        Ok(note) => Ok(Some(NostrEvent::from(&note))),
        Err(_) => Ok(None),
    }
}

/// Get the latest version of a replaceable event
pub async fn handle_replaceable(
    state: &Arc<AppState>,
    params: ReplaceableParams,
) -> Result<Option<NostrEvent>, Box<dyn std::error::Error>> {
    let txn = Transaction::new(&state.ndb)?;

    let author_vec = hex::decode(&params.author)?;
    let author: [u8; 32] = author_vec.try_into().map_err(|_| "Invalid author length")?;

    let mut filter = Filter::new()
        .authors([&author])
        .kinds([params.kind as u64])
        .limit(1);

    // Add identifier filter if provided
    if let Some(identifier) = &params.identifier {
        filter = filter.tags([identifier.as_str()], 'd');
    }

    let results = state.ndb.query(&txn, &[filter.build()], 1)?;

    if let Some(result) = results.first() {
        Ok(Some(NostrEvent::from(&result.note)))
    } else {
        Ok(None)
    }
}

/// Count the number of events matching filters
pub async fn handle_count(
    state: &Arc<AppState>,
    params: CountParams,
) -> Result<u64, Box<dyn std::error::Error>> {
    let txn = Transaction::new(&state.ndb)?;

    let filters: Vec<Filter> = params.filters.iter().map(|f| Filter::from_json(&f.to_string()).unwrap()).collect();
    let results = state.ndb.query(&txn, &filters, 1000)?; // Use a reasonable limit for counting

    Ok(results.len() as u64)
}

/// Get supported features
pub async fn handle_supports() -> Result<Vec<Features>, Box<dyn std::error::Error>> {
    Ok(vec![
        Features::Search,
        Features::ReplaceableEvents,
        Features::Count,
        Features::Subscribe,
    ])
}

/// Get events by filters (alias for subscribe)
pub async fn handle_filters(
    state: &Arc<AppState>,
    params: SubscribeParams,
) -> Result<Subscription, Box<dyn std::error::Error>> {
    handle_subscribe(state, params).await
}

/// Subscribe to events in the database based on filters
pub async fn handle_subscribe(
    _state: &Arc<AppState>,
    params: SubscribeParams,
) -> Result<Subscription, Box<dyn std::error::Error>> {
    // Generate a unique subscription ID
    let sub_id = uuid::Uuid::new_v4().to_string();

    // For now, we'll return the subscription info
    // In a real implementation, you might want to store active subscriptions
    // and handle streaming events asynchronously

    Ok(Subscription {
        id: sub_id,
        filters: params.filters,
    })
}

/// Lookup user profiles by search query
pub async fn handle_lookup(
    state: &Arc<AppState>,
    params: LookupParams,
) -> Result<Vec<ProfilePointer>, Box<dyn std::error::Error>> {
    let txn = Transaction::new(&state.ndb)?;

    // Search for profiles by querying kind 0 events (profile metadata)
    let filter = Filter::new()
        .kinds([0])
        .search(&params.query)
        .limit(params.limit.unwrap_or(50))
        .build();

    let results = state.ndb.query(&txn, &[filter], params.limit.unwrap_or(50) as i32)?;

    let mut profiles = Vec::new();

    for result in results {
        // Get the profile record for each result
        if let Ok(profile_record) = state.ndb.get_profile_by_pubkey(&txn, result.note.pubkey()) {
            if let Some(profile) = profile_record.record().profile() {
                profiles.push(ProfilePointer {
                    pubkey: hex::encode(result.note.pubkey()),
                    name: profile.name().map(|s| s.to_string()),
                    display_name: profile.display_name().map(|s| s.to_string()),
                    about: profile.about().map(|s| s.to_string()),
                    picture: profile.picture().map(|s| s.to_string()),
                    banner: profile.banner().map(|s| s.to_string()),
                    nip05: profile.nip05().map(|s| s.to_string()),
                    lud06: profile.lud06().map(|s| s.to_string()),
                    lud16: profile.lud16().map(|s| s.to_string()),
                });
            }
        }
    }

    Ok(profiles)
}
