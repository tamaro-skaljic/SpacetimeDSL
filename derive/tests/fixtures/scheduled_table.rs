//! Covers a scheduled table: `scheduled(<reducer or procedure>)` on the `#[table]`
//! attribute plus the `scheduled_id` / `scheduled_at` column pair SpacetimeDB requires, which
//! the generator has to carry through the create argument struct unchanged.
//!
//! `ReminderTimer` names its function by a qualified path, which the bindings accept.

#[spacetimedsl::dsl(plural_accessor = cleanup_timers, method(update = false))]
#[spacetimedb::table(accessor = cleanup_timer, scheduled(run_cleanup))]
pub struct CleanupTimer {
    #[primary_key]
    #[auto_inc]
    #[create_wrapper]
    scheduled_id: u64,

    scheduled_at: spacetimedb::ScheduleAt,
}

#[spacetimedsl::dsl(plural_accessor = reminder_timers, method(update = false))]
#[spacetimedb::table(accessor = reminder_timer, scheduled(crate::timers::send_reminder))]
pub struct ReminderTimer {
    #[primary_key]
    #[auto_inc]
    #[create_wrapper]
    scheduled_id: u64,

    scheduled_at: spacetimedb::ScheduleAt,
}
