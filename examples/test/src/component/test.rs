use {
    crate::{entity::EntityId, spacetimedsl::prelude::*},
    spacetimedb::{ScheduleAt, Timestamp},
};

/// A Position in the World.
#[spacetimedsl::dsl(
    plural_accessor = tests,
    method(update = true),
)]
#[spacetimedb::table(
    accessor = test,
    public,
)]
pub struct Test {
    /// The unique ID of the World.
    #[primary_key]
    #[auto_inc]
    #[create_wrapper]
    id: u128,

    #[use_wrapper(crate::entity::EntityId)]
    pub wrapped_option: Option<u128>,

    // TODO: https://github.com/tamaro-skaljic/SpacetimeDSL/issues/32 Add #[unique] if it's allowed by SpacetimeDB
    // #[unique]
    // pub unique_option: Option<u128>,

    // TODO: https://github.com/tamaro-skaljic/SpacetimeDSL/issues/32 Add unique_wrapped_option if it's allowed by SpacetimeDB
    // #[unique]
    // #[use_wrapper(crate::entity::EntityId)]
    // pub unique_wrapped_option: Option<u128>,
    #[unique]
    #[use_wrapper(crate::entity::EntityId)]
    pub wrapped_unique: u128,

    #[index(btree)]
    #[use_wrapper(crate::entity::EntityId)]
    #[foreign_key(path = crate::entity, table = entity, column = obj_id, on_delete = Delete)]
    pub wrapped_index: u128,

    #[index(btree)]
    pub btree_index: u128,

    #[unique]
    #[use_wrapper(crate::entity::EntityId)]
    #[foreign_key(path = crate::entity, table = entity, column = obj_id, on_delete = Delete)]
    pub unique: u128,

    pub string: String,

    #[index(btree)]
    pub index_on_string: String,

    #[index(btree)]
    #[create_wrapper]
    pub index_on_wrapped_string: String,

    #[unique]
    #[create_wrapper]
    pub unique_on_wrapped_string: String,

    #[create_wrapper]
    pub wrapped_string_option: Option<String>,

    // FIXME: #[index(btree)] // Index on option is currently not supported.
    #[create_wrapper]
    pub wrapped_timestamp_option: Option<Timestamp>,

    #[index(direct)]
    #[unique]
    pub direct_index: u8,

    pub tags: Vec<String>,

    created_at: Timestamp,

    modified_at: Timestamp,
    // TODO: Vec<T> columns with index, unique and solo, with wrap and without
    scheduled_at: ScheduleAt,
}

#[spacetimedsl::dsl(
    plural_accessor = ship_objects,
    method(update = true),
    unique_index(accessor = id_and_sobj),
)]
#[spacetimedb::table(
    accessor = ship_object,
    index(accessor = id_and_sobj, btree(columns = [id, sobj_id])),
    public,
)]
pub struct ShipObject {
    #[primary_key]
    #[auto_inc]
    #[create_wrapper]
    id: u64,

    #[unique]
    #[auto_inc]
    #[create_wrapper]
    pub sobj_id: u64,

    #[unique]
    #[use_wrapper(crate::entity::EntityId)]
    #[foreign_key(path = crate::entity, table = entity, column = obj_id, on_delete = Error)]
    pub entity_id: u128,
}

#[spacetimedsl::dsl(
    plural_accessor = space_ship_objects,
    method(update = true),
)]
#[spacetimedb::table(
    accessor = space_ship_object,
    index(accessor = id_and_sobj, btree(columns = [id, sobj_id])),
    public,
)]
pub struct SpaceShipObject {
    #[primary_key]
    #[auto_inc]
    #[create_wrapper]
    id: u64,

    #[unique]
    #[auto_inc]
    #[create_wrapper]
    pub sobj_id: u64,

    #[unique]
    #[use_wrapper(crate::entity::EntityId)]
    #[foreign_key(path = crate::entity, table = entity, column = obj_id, on_delete = Error)]
    pub entity_id: u128,
}

#[spacetimedsl::dsl(
    plural_accessor = modules1,
    table = module1,
    method(update = true),
    unique_index(accessor = database_and_parent_id_and_name),
)]
#[spacetimedb::table(
    accessor = module1,
    index(accessor = database_and_parent_id_and_name, btree(columns = [database_id, parent_id, name])),
    public,
)]
#[spacetimedsl::dsl(
    plural_accessor = modules2,
    table = module2,
    method(update = true),
    unique_index(accessor = database_and_name_and_parent_id),
)]
#[spacetimedb::table(
    accessor = module2,
    index(accessor = database_and_name_and_parent_id, btree(columns = [database_id, name, parent_id])),
    public,
)]
pub struct Module {
    #[primary_key]
    #[auto_inc]
    #[create_wrapper]
    id: u128,

    database_id: u128,

    pub name: String,

    pub parent_id: u128,

    #[default(0u128)]
    pub test: u128,
}

pub fn run_tests(dsl: &DSL<'_, ReducerContext>) -> Result<(), String> {
    let ctx = dsl.ctx();

    let player = dsl.create_entity()?;
    let other_player = dsl.create_entity()?;

    let world1 = dsl.create_test(CreateTest {
        wrapped_option: None,
        wrapped_unique: player.get_obj_id(),
        wrapped_index: player.get_obj_id(),
        btree_index: player.get_obj_id().value(),
        unique: player.get_obj_id(),
        string: "string".to_string(),
        index_on_string: "index_on_string".to_string(),
        index_on_wrapped_string: "index_on_wrapped_string".to_string(),
        unique_on_wrapped_string: "unique_on_wrapped_string".to_string(),
        wrapped_string_option: Some("wrapped_string_option".to_string()),
        wrapped_timestamp_option: Some(ctx.timestamp),
        direct_index: 0,
        tags: vec![],
        scheduled_at: ScheduleAt::Time(ctx.timestamp),
    })?;

    let mut world2 = dsl.create_test(CreateTest {
        wrapped_option: Some(player.get_obj_id()),
        wrapped_unique: other_player.get_obj_id(),
        wrapped_index: player.get_obj_id(),
        btree_index: player.get_obj_id().value(),
        unique: other_player.get_obj_id(),
        string: "string".to_string(),
        index_on_string: "index_on_string".to_string(),
        index_on_wrapped_string: "index_on_wrapped_string".to_string(),
        unique_on_wrapped_string: "unique_on_wrapped_string2".to_string(),
        wrapped_string_option: Some("wrapped_string_option".to_string()),
        wrapped_timestamp_option: Some(ctx.timestamp),
        direct_index: 1,
        tags: vec![],
        scheduled_at: ScheduleAt::Time(ctx.timestamp),
    })?;

    let tags = world2.get_tags_mut();
    tags.push("new_tag".to_string());
    world2 = dsl.update_test_by_id(world2)?;

    if world2.get_tags().len() != 1 || world2.get_tags()[0].ne("new_tag") {
        return Err("Tags should have been updated to contain 'new_tag'".to_string());
    }

    world2.get_tags_mut().clear();
    world2 = dsl.update_test_by_id(world2)?;

    if !world2.get_tags().is_empty() {
        return Err("Tags should have been updated to contain nothing".to_string());
    }

    world2 = dsl.get_test_by_id(&world2)?;

    if !world2.get_tags().is_empty() {
        return Err("Tags should have been updated to contain nothing".to_string());
    }

    let wrapped_option_of_world1: Option<EntityId> = world1.get_wrapped_option();
    if wrapped_option_of_world1.is_some() {
        return Err("wrapped_option of a Test created with None should be None!".to_string());
    }

    world2.set_wrapped_option(None);
    world2.set_wrapped_option(&player);
    world2.set_wrapped_option(player.get_obj_id());
    world2.set_wrapped_option(player.get_obj_id());

    // TODO: Add commented lines if https://github.com/tamaro-skaljic/SpacetimeDSL/issues/21 is added
    for (argument, found_test_count) in [
        ("&Entity", dsl.get_tests_by_wrapped_index(&player).count()),
        (
            "EntityId",
            dsl.get_tests_by_wrapped_index(player.get_obj_id()).count(),
        ),
        (
            "&EntityId",
            dsl.get_tests_by_wrapped_index(&player.get_obj_id()).count(),
        ),
        (
            "the getter of the column",
            dsl.get_tests_by_wrapped_index(world2.get_wrapped_index())
                .count(),
        ),
    ] {
        if found_test_count.ne(&2) {
            return Err(format!(
                "get_tests_by_wrapped_index called with {argument} should find both Tests whose wrapped_index is the player! Found: {found_test_count}"
            ));
        }
    }
    //let _ = dsl.get_tests_by_wrapped_index(&player..);
    //let _ = dsl.get_tests_by_wrapped_index(world2.get_wrapped_index()..);

    let deletion = dsl.delete_tests_by_wrapped_index(&player)?;
    if deletion.entries.len().ne(&2) {
        return Err(format!(
            "delete_tests_by_wrapped_index should delete both Tests whose wrapped_index is the player! Got:\n{deletion}"
        ));
    }
    // The borrowed form comes first: the id is still used afterwards, so the `&` is not
    // needless and `clippy --fix` keeps it.
    let obj_id = player.get_obj_id();
    for (argument, deletion) in [
        ("&EntityId", dsl.delete_tests_by_wrapped_index(&obj_id)?),
        ("EntityId", dsl.delete_tests_by_wrapped_index(obj_id)?),
        (
            "the getter of the column",
            dsl.delete_tests_by_wrapped_index(world2.get_wrapped_index())?,
        ),
    ] {
        if !deletion.entries.is_empty() {
            return Err(format!(
                "delete_tests_by_wrapped_index called with {argument} should find nothing left to delete! Got:\n{deletion}"
            ));
        }
    }
    //let _ = dsl.delete_tests_by_wrapped_index(&player..);
    //let _ = dsl.delete_tests_by_wrapped_index(&player..&player);
    //let _ = dsl.delete_tests_by_wrapped_index(world2.get_wrapped_index()..);
    //let _ = dsl.delete_tests_by_wrapped_index(world2.get_wrapped_index()..world2.get_wrapped_index());

    let found_test_count = dsl
        .get_tests_by_btree_index(world2.get_btree_index())
        .count();
    if found_test_count.ne(&0) {
        return Err(format!(
            "get_tests_by_btree_index should find no Test after both were deleted! Found: {found_test_count}"
        ));
    }
    //let _ = dsl.get_tests_by_btree_index(world2.get_btree_index()..);

    let deletion = dsl.delete_tests_by_btree_index(world2.get_btree_index())?;
    if !deletion.entries.is_empty() {
        return Err(format!(
            "delete_tests_by_btree_index should find nothing left to delete after both Tests were deleted! Got:\n{deletion}"
        ));
    }
    //let _ = dsl.delete_tests_by_btree_index(world2.get_btree_index()..);

    dsl.create_ship_object(CreateShipObject {
        entity_id: player.get_obj_id(),
    })?;

    if let Ok(success) = dsl.delete_entity_by_obj_id(&player) {
        return Err(format!(
            "The deletion of the entity player shouldn't have worked because ship_object.entity_id has a foreign key on the entity id with Error strategy Got: {success}",
        ));
    };

    // TODO: https://github.com/tamaro-skaljic/SpacetimeDSL/issues/32 Add test for SetNone strategy if it's implemented

    // This would produce a compilation error if the column order in unique multi column indices differ from the order in the table
    dsl.get_module1_by_database_and_parent_id_and_name(&0, &0, "")
        .expect_err("The module shouldn't exist");
    dsl.get_module2_by_database_and_name_and_parent_id(&0, "", &0)
        .expect_err("The module shouldn't exist");

    Ok(())
}
