use super::recipe_list::RECIPES;
use mod_api::*;

const OFF: &[u8] = br#"{"neoforge:conditions":[{"type":"neoforge:false"}]}"#;

// --------- turn off ---------

pub fn turn_off(event: &mut DataPackFilesEvent<'_>) {
    event.files.extend(RECIPES.lines().map(off_file));
}

fn off_file(recipe: &str) -> (String, Vec<u8>) {
    (format!("recipe/minecraft:{recipe}"), OFF.to_vec())
}
