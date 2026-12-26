use crate::ground::pile::Pile;
use mod_api::Host;

pub struct Recipe {
    parts: &'static [&'static str],
    pub makes: &'static str,
    pub count: u32,
}

// --------- list ---------

const RECIPES: &[Recipe] = &[];

// --------- search ---------

pub fn find(host: &dyn Host, pile: &Pile) -> Option<&'static Recipe> {
    let mut lying: Vec<String> = pile.stacks().map(|stack| stack.item().id(host)).collect();
    lying.sort_unstable();
    RECIPES.iter().find(|recipe| {
        let mut parts = recipe.parts.to_vec();
        parts.sort_unstable();
        parts == lying
    })
}
