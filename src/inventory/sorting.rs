use crate::inventory::storage::Storage;
use crate::inventory::weight;
use mod_api::{ClientHost, ItemStack};
use std::cmp::Ordering;

#[derive(Clone, Copy, PartialEq)]
pub enum SortBy {
    Name,
    Weight,
    Count,
}

pub const SORTS: [SortBy; 3] = [SortBy::Name, SortBy::Weight, SortBy::Count];

impl SortBy {
    pub fn name(self) -> &'static str {
        match self {
            Self::Name => "Name",
            Self::Weight => "Weight",
            Self::Count => "Count",
        }
    }

    fn starts_descending(self) -> bool {
        self != Self::Name
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct Sorting {
    pub by: SortBy,
    pub descending: bool,
}

impl Sorting {
    pub fn pressed(current: Option<Self>, by: SortBy) -> Self {
        match current.filter(|sorting| sorting.by == by) {
            Some(sorting) => Self { by, descending: !sorting.descending },
            None => Self { by, descending: by.starts_descending() },
        }
    }

    fn compare(self, a: &Entry, b: &Entry) -> Ordering {
        let order = match self.by {
            SortBy::Name => a.name.cmp(&b.name),
            SortBy::Weight => a.weight.cmp(&b.weight),
            SortBy::Count => a.count.cmp(&b.count),
        };
        let order = if self.descending { order.reverse() } else { order };
        order.then_with(|| a.name.cmp(&b.name))
    }
}

struct Entry {
    index: u32,
    name: String,
    weight: u32,
    count: u32,
}

// --------- which stored items, in order ---------

pub fn sorted(host: &dyn ClientHost, storage: &Storage, sorting: Sorting) -> Vec<u32> {
    let mut entries = entries(host, storage);
    entries.sort_by(|a, b| sorting.compare(a, b));
    entries.into_iter().map(|entry| entry.index).collect()
}

pub fn found(host: &dyn ClientHost, storage: &Storage, search: &str) -> Vec<u32> {
    let search = search.trim().to_lowercase();
    let entries = entries(host, storage).into_iter();
    entries.filter(|entry| entry.name.contains(&search)).map(|entry| entry.index).collect()
}

fn entries(host: &dyn ClientHost, storage: &Storage) -> Vec<Entry> {
    (0..storage.slot_count())
        .filter_map(|index| Some(entry(host, index, &storage.everything_at(index as usize)?)))
        .collect()
}

fn entry(host: &dyn ClientHost, index: u32, stack: &ItemStack) -> Entry {
    let count = stack.count();
    Entry {
        index,
        name: host.hover_name(stack).to_lowercase(),
        weight: weight::of_one(host, stack).saturating_mul(count),
        count,
    }
}
