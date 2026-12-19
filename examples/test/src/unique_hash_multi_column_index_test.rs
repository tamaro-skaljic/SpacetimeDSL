//! A unique index over several columns that is a hash index, beside one that is a B-tree index.
//!
//! The snapshots in `spacetimedsl_derive` show that `unique_index` gives a hash index over
//! several columns the check of a B-tree one, but only a module that is actually published
//! proves that the check refuses a second row, on create and on update, with the columns of
//! the index that refuses it.

use crate::spacetimedsl::prelude::*;

/// A lesson of a school's timetable: a classroom holds one lesson per period, and a teacher
/// teaches one lesson per period.
#[spacetimedsl::dsl(
    plural_accessor = lessons,
    method(update = true),
    unique_index(accessor = room_and_period),
    unique_index(accessor = teacher_and_period),
)]
#[spacetimedb::table(
    accessor = lesson,
    index(accessor = room_and_period, hash(columns = [room_number, period])),
    index(accessor = teacher_and_period, btree(columns = [teacher_id, period])),
    public,
)]
pub struct Lesson {
    #[primary_key]
    #[auto_inc]
    #[create_wrapper]
    id: u64,

    pub room_number: u32,

    pub teacher_id: u64,

    pub period: u8,
}

const ROOM: u32 = 101;

const OTHER_ROOM: u32 = 102;

const TEACHER: u64 = 1;

const OTHER_TEACHER: u64 = 2;

const SUBSTITUTE_TEACHER: u64 = 3;

const PERIOD: u8 = 1;

/// Schedules a lesson; refuses a second lesson in its classroom and period through the hash
/// index, and a second lesson of its teacher in that period through the B-tree index; refuses
/// moving another lesson into its classroom and period; gives it a substitute teacher, keeping
/// its classroom and period; and finds it through the hash index.
pub(crate) fn run_tests<T: WriteContext>(dsl: &DSL<'_, T>) -> Result<(), String> {
    let mut first_lesson = dsl
        .create_lesson(CreateLesson {
            room_number: ROOM,
            teacher_id: TEACHER,
            period: PERIOD,
        })
        .map_err(|error| format!("Should be able to schedule a lesson! Got:\n{error}"))?;

    expect_unique_constraint_violation_on(
        dsl.create_lesson(CreateLesson {
            room_number: ROOM,
            teacher_id: OTHER_TEACHER,
            period: PERIOD,
        }),
        "room_number",
        "A second lesson in the same classroom and period",
    )?;

    expect_unique_constraint_violation_on(
        dsl.create_lesson(CreateLesson {
            room_number: OTHER_ROOM,
            teacher_id: TEACHER,
            period: PERIOD,
        }),
        "teacher_id",
        "A second lesson of the same teacher in the same period",
    )?;

    let mut second_lesson = dsl
        .create_lesson(CreateLesson {
            room_number: OTHER_ROOM,
            teacher_id: OTHER_TEACHER,
            period: PERIOD,
        })
        .map_err(|error| {
            format!(
                "Should be able to schedule a lesson in another classroom with another teacher! Got:\n{error}"
            )
        })?;

    second_lesson.set_room_number(ROOM);

    expect_unique_constraint_violation_on(
        dsl.update_lesson_by_id(second_lesson),
        "room_number",
        "Moving another lesson into the same classroom and period",
    )?;

    let first_lesson_id = first_lesson.get_id();

    first_lesson.set_teacher_id(SUBSTITUTE_TEACHER);

    dsl.update_lesson_by_id(first_lesson).map_err(|error| {
        format!(
            "Should be able to give a lesson a substitute teacher in its own classroom and period! Got:\n{error}"
        )
    })?;

    let found = dsl
        .get_lesson_by_room_and_period(&ROOM, &PERIOD)
        .map_err(|error| {
            format!(
                "Should find the lesson through the hash index over its classroom and period! Got:\n{error}"
            )
        })?;

    if found.get_id().ne(&first_lesson_id) {
        return Err(format!(
            "The lesson found through the hash index should be the first lesson {}, got {}",
            first_lesson_id,
            found.get_id()
        ));
    }

    Ok(())
}

/// That `result` is the violation of the unique index over `column_name` and the period,
/// which `attempt` describes.
fn expect_unique_constraint_violation_on(
    result: Result<Lesson, SpacetimeDSLError>,
    column_name: &str,
    attempt: &str,
) -> Result<(), String> {
    match result {
        Err(SpacetimeDSLError::UniqueConstraintViolation {
            column_names_and_row_values,
            ..
        }) if column_names_and_row_values.contains(column_name) => Ok(()),
        Err(other) => Err(format!(
            "{attempt} should violate the unique index over `{column_name}` and `period`, got another error:\n{other}"
        )),
        Ok(_) => Err(format!(
            "{attempt} should violate the unique index over `{column_name}` and `period`, but it succeeded"
        )),
    }
}
