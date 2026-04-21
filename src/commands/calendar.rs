use crate::jmap::authenticated_client;
use crate::models::Output;

pub async fn list_calendars() -> anyhow::Result<()> {
    let client = authenticated_client().await?;
    let calendars = client.list_calendars().await?;
    Output::success(calendars).print();
    Ok(())
}

pub async fn list_events(
    calendar: Option<&str>,
    from: Option<&str>,
    to: Option<&str>,
    limit: u32,
) -> anyhow::Result<()> {
    let client = authenticated_client().await?;

    let calendar_id = if let Some(name) = calendar {
        Some(client.find_calendar(name).await?.id)
    } else {
        None
    };

    let events = client
        .list_events(calendar_id.as_deref(), from, to, limit)
        .await?;
    Output::success(events).print();
    Ok(())
}

pub async fn get_event(event_id: &str) -> anyhow::Result<()> {
    let client = authenticated_client().await?;
    let event = client.get_event(event_id).await?;
    Output::success(event).print();
    Ok(())
}
