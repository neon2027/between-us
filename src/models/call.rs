use laravel::db::values;
use laravel::model::{create, model, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::User;

#[model(route_key = "code")]
pub struct Call {
    pub id: u64,
    pub code: String,
    pub kind: CallKind,
    pub host_id: u64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum CallKind {
    Audio,
    Video,
}

impl CallKind {
    pub fn name(self) -> &'static str {
        match self {
            CallKind::Audio => "Audio",
            CallKind::Video => "Video",
        }
    }
}

#[model]
pub struct CallUsage {
    pub id: u64,
    pub user_id: u64,
    pub month: String,
    pub kind: CallKind,
    #[default]
    pub minutes: i32,
    pub last_counted_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl CallUsage {
    pub async fn minutes_used(user: &User, kind: CallKind) -> laravel::Result<u32> {
        let usage = CallUsage::first_where(
            CallUsage::user_id.eq(user.id) & CallUsage::month.eq(current_month()) & CallUsage::kind.eq(kind),
        )
        .await?;

        Ok(usage.map_or(0, |usage| usage.minutes.max(0) as u32))
    }

    pub async fn minutes_left(user: &User, kind: CallKind) -> laravel::Result<u32> {
        let used = Self::minutes_used(user, kind).await?;

        Ok(user.plan.minutes(kind).saturating_sub(used))
    }

    /// Counts one minute of a connected call, at most once every 55 seconds per user and kind...
    pub async fn count_minute(user: &User, kind: CallKind) -> laravel::Result<bool> {
        let mut usage = CallUsage::first_or_create(
            CallUsage::user_id.eq(user.id) & CallUsage::month.eq(current_month()) & CallUsage::kind.eq(kind),
            create!(CallUsage {
                last_counted_at: None::<Timestamp>,
                ..
            }),
        )
        .await?;

        let cutoff = laravel::now().timestamp().minus(55.seconds());
        let claimed = CallUsage::query()
            .filter(
                CallUsage::id.eq(usage.id)
                    & (CallUsage::last_counted_at.is_null() | CallUsage::last_counted_at.le(cutoff)),
            )
            .update_values(values! { last_counted_at: laravel::now().timestamp() })
            .await?;

        if claimed == 0 {
            return Ok(false);
        }

        update!(usage { minutes += 1 }).await?;

        Ok(true)
    }
}

fn current_month() -> String {
    laravel::now().format("%Y-%m").to_string()
}
