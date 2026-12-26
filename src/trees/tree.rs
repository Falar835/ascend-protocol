use mod_api::*;
use std::collections::{HashSet, VecDeque};

const LOGS: &str = "minecraft:logs";
const LEAVES: &str = "minecraft:leaves";
const MOST_LOGS: usize = 512;
const MOST_LEAVES: usize = 2000;
const FEWEST_LEAVES: usize = 4;
const WIDEST: i32 = 10;
const LEAF_REACH: i32 = 6;

pub type Pos = [i32; 3];

pub struct Part {
    pub pos: Pos,
    pub state: BlockState,
    pub log: bool,
    pub visible: bool,
}

// --------- finding ---------

pub fn find(host: &dyn Host, level: LevelRef, cut: Pos, state: BlockState) -> Option<Vec<Part>> {
    if host.block_in_tag(state.block(), LOGS) != Some(true) {
        return None;
    }
    let mut parts = find_logs(host, level, cut, state)?;
    let logs = parts.len();
    parts.extend(find_leaves(host, level, &parts)?);
    if parts.len() - logs < FEWEST_LEAVES {
        return None;
    }
    hide_covered(&mut parts);
    Some(parts)
}

pub fn count_logs(host: &dyn Host, level: LevelRef, cut: Pos, state: BlockState) -> usize {
    find(host, level, cut, state).map_or(0, |parts| logs_in(&parts))
}

fn logs_in(parts: &[Part]) -> usize {
    parts.iter().filter(|part| part.log).count()
}

fn find_logs(host: &dyn Host, level: LevelRef, cut: Pos, state: BlockState) -> Option<Vec<Part>> {
    let mut seen = HashSet::from([cut]);
    let mut waiting = VecDeque::from([cut]);
    let mut logs = vec![part(cut, state, true)];
    while let Some(from) = waiting.pop_front() {
        for pos in around(from) {
            if !in_range(cut, pos) || !seen.insert(pos) {
                continue;
            }
            let Some(found) = level.block_state(host, pos) else {
                continue;
            };
            if found.block() != state.block() {
                continue;
            }
            logs.push(part(pos, found, true));
            waiting.push_back(pos);
            if logs.len() > MOST_LOGS {
                return None;
            }
        }
    }
    Some(logs)
}

fn find_leaves(host: &dyn Host, level: LevelRef, logs: &[Part]) -> Option<Vec<Part>> {
    let mut seen: HashSet<Pos> = logs.iter().map(|log| log.pos).collect();
    let mut waiting: VecDeque<(Pos, i32)> = logs.iter().map(|log| (log.pos, 0)).collect();
    let mut leaves = Vec::new();
    while let Some((from, distance)) = waiting.pop_front() {
        if distance == LEAF_REACH {
            continue;
        }
        for pos in touching(from) {
            if seen.contains(&pos) {
                continue;
            }
            let Some(state) = natural_leaf(host, level, pos, distance + 1) else {
                continue;
            };
            seen.insert(pos);
            leaves.push(part(pos, state, false));
            waiting.push_back((pos, distance + 1));
            if leaves.len() > MOST_LEAVES {
                return None;
            }
        }
    }
    Some(leaves)
}

fn natural_leaf(host: &dyn Host, level: LevelRef, pos: Pos, distance: i32) -> Option<BlockState> {
    let state = level.block_state(host, pos)?;
    if host.block_in_tag(state.block(), LEAVES) != Some(true) {
        return None;
    }
    let natural = level.block_property(host, pos, "persistent")? == "false";
    let ours = level.block_property(host, pos, "distance")? == distance.to_string();
    (natural && ours).then_some(state)
}

// --------- parts ---------

fn part(pos: Pos, state: BlockState, log: bool) -> Part {
    Part { pos, state, log, visible: true }
}

fn hide_covered(parts: &mut [Part]) {
    let taken: HashSet<Pos> = parts.iter().map(|part| part.pos).collect();
    for part in parts {
        part.visible = part.log || touching(part.pos).iter().any(|pos| !taken.contains(pos));
    }
}

// --------- neighbours ---------

fn in_range(cut: Pos, pos: Pos) -> bool {
    pos[1] >= cut[1]
        && (pos[0] - cut[0]).abs() <= WIDEST
        && (pos[2] - cut[2]).abs() <= WIDEST
}

fn around([x, y, z]: Pos) -> impl Iterator<Item = Pos> {
    (0..27)
        .filter(|i| *i != 13)
        .map(move |i| [x + i % 3 - 1, y + i / 9 - 1, z + i / 3 % 3 - 1])
}

fn touching([x, y, z]: Pos) -> [Pos; 6] {
    [
        [x + 1, y, z],
        [x - 1, y, z],
        [x, y + 1, z],
        [x, y - 1, z],
        [x, y, z + 1],
        [x, y, z - 1],
    ]
}
