use super::biomes::Biome;
use super::ice_land;
use super::ice_sea::{self, IceKind, SeaIce};
use super::magma::Melt;
use super::noise::{layered, mix_to, plates, random, step};
use super::place::Place;
use super::stream_bed::{Face, HOLLOW_SIDE};
use super::salt_flat::{FLAT, SaltGround, ridge};
use crate::snow::air::{self, Depth};
use crate::snow::snow_blocks::{NATURAL_SNOW, SNOW};
use crate::salt::salt_blocks::{CLEAN, NATURAL_SALT, SALTED_DIRT};
use crate::volcano::scoria::SCORIA;
use super::volcanoes::VolcanoGround;
use mod_api::*;

const HARD_STONE_TOP: i32 = 0;
pub const SEA_Y: i32 = 62;
const STEEP: i32 = 3;
const ICE_CLIFF_TOP: i32 = 70;
const LAST_SNOW: f64 = 0.33;

// --------- blocks ---------

pub struct Blocks {
    air: BlockKey,
    water: BlockKey,
    bedrock: BlockKey,
    hard_stone: BlockKey,
    stone: BlockKey,
    dirt: BlockKey,
    coarse_dirt: BlockKey,
    grass: BlockKey,
    sand: BlockKey,
    sandstone: BlockKey,
    gravel: BlockKey,
    mud: BlockKey,
    basalt: BlockKey,
    snow: BlockKey,
    packed_ice: BlockKey,
    ice: BlockKey,
    blue_ice: BlockKey,
    brittle_ice: BlockKey,
    powder_snow: BlockKey,
    lava: BlockKey,
    magma: BlockKey,
    obsidian: BlockKey,
    tuff: BlockKey,
    scoria: BlockKey,
    blackstone: BlockKey,
    sulfur: BlockKey,
    cobblestone: BlockKey,
    mossy_stone: BlockKey,
    moss: BlockKey,
    salt: BlockKey,
    salted_dirt: BlockKey,
    snow_layers: BlockKey,
}

impl Blocks {
    pub fn snow_layers(&self) -> BlockKey {
        self.snow_layers
    }

    pub fn salt(&self) -> BlockKey {
        self.salt
    }

    pub fn scoria(&self) -> BlockKey {
        self.scoria
    }

    pub fn water(&self) -> BlockKey {
        self.water
    }

    pub fn find(registrar: &mut dyn Registrar) -> Self {
        let salt = registrar.block_key(NATURAL_SALT);
        let salted_dirt = registrar.block_key(SALTED_DIRT);
        let snow = registrar.block_key(NATURAL_SNOW);
        let snow_layers = registrar.block_key(SNOW);
        let scoria = registrar.block_key(SCORIA);
        let mut block = |name: &str| registrar.block_key(&format!("minecraft:{name}"));
        Self {
            air: block("air"),
            water: block("water"),
            bedrock: block("bedrock"),
            hard_stone: block("deepslate"),
            stone: block("stone"),
            dirt: block("dirt"),
            coarse_dirt: block("coarse_dirt"),
            grass: block("grass_block"),
            sand: block("sand"),
            sandstone: block("sandstone"),
            gravel: block("gravel"),
            mud: block("mud"),
            basalt: block("basalt"),
            snow,
            packed_ice: block("packed_ice"),
            ice: block("ice"),
            blue_ice: block("blue_ice"),
            brittle_ice: block("brittle_ice"),
            powder_snow: block("powder_snow"),
            lava: block("lava"),
            magma: block("magma_block"),
            obsidian: block("obsidian"),
            tuff: block("tuff"),
            scoria,
            blackstone: block("blackstone"),
            sulfur: block("sulfur"),
            cobblestone: block("cobblestone"),
            mossy_stone: block("mossy_cobblestone"),
            moss: block("moss_block"),
            salt,
            salted_dirt,
            snow_layers,
        }
    }
}

// --------- one column ---------

pub struct Column {
    pub x: i32,
    pub z: i32,
    pub floor: i32,
    pub water: i32,
    pub fall_from: i32,
    pub drop: i32,
    pub place: Place,
}

#[derive(Clone, Copy)]
struct Skin {
    top: BlockKey,
    under: BlockKey,
    under_from: i32,
    stone_from: i32,
}

pub struct Ice {
    kind: IceKind,
    top: i32,
    snow_from: i32,
    ice_to: i32,
}

pub struct Layers {
    skin: Skin,
    ice: Option<Ice>,
    bridge: Option<i32>,
    river_ice: bool,
    crust: Option<BlockKey>,
    volcano: bool,
    face: Option<Face>,
    moss: f64,
}

impl Column {
    fn wet(&self) -> bool {
        self.floor < self.water
    }

    fn bridge(&self) -> Option<i32> {
        self.place.bridge.map(|top| SEA_Y + top.round() as i32).filter(|top| *top > self.floor + 1)
    }

    fn windswept(&self, seed: i64) -> bool {
        ice_land::is_windswept(seed, self.x, self.z, self.place.warmth)
    }

    fn above_water(&self) -> i32 {
        self.floor - SEA_Y
    }

    fn noise(&self, seed: i64, salt: u64, size: f64, layers: u32) -> f64 {
        layered(seed, salt, f64::from(self.x) / size, f64::from(self.z) / size, layers)
    }

    pub fn layers(&self, blocks: &Blocks, seed: i64) -> Layers {
        let skin = self.weathered(blocks, seed, self.skin(blocks, seed));
        let ice = self.sea_ice(seed);
        Layers {
            skin,
            ice,
            bridge: self.bridge(),
            face: self.place.face,
            moss: self.place.bank.map_or(0.0, |bank| bank.moss),
            river_ice: self.place.frozen_river && self.wet(),
            crust: self.lava_crust(blocks, seed),
            volcano: self.place.biome == Biome::Volcano,
        }
    }

    // --------- beside rivers and streams ---------

    fn bank_skin(&self, blocks: &Blocks, seed: i64) -> Option<Skin> {
        let bank = self.place.bank?;
        let loose = |top, deep| Skin { top, under: blocks.stone, under_from: deep, stone_from: deep };
        let patch = self.noise(seed, 402, 38.0, 2) + 0.25 * (self.noise(seed, 408, 7.0, 2) - 0.5);
        let from_rock = bank.spray > 0.05 || bank.gorge > 5.0;
        let bed = if patch > 0.5 || from_rock { blocks.gravel } else { blocks.sand };
        if bank.stone {
            let kind = random(seed, 409, self.x, self.z);
            let top = match kind {
                _ if kind < bank.moss => blocks.mossy_stone,
                _ if kind > 0.7 => blocks.cobblestone,
                _ => blocks.stone,
            };
            return Some(loose(top, 1));
        }
        if self.wet() {
            return from_rock.then(|| loose(bed, 2));
        }
        let ragged = 2.5 * (self.noise(seed, 410, 6.0, 2) - 0.5);
        let beach = 0.8 + 7.5 * bank.beach + ragged;
        if bank.away < beach && self.drop <= STEEP {
            return Some(loose(bed, 3));
        }
        let worn = self.noise(seed, 411, 9.0, 2) > 0.56;
        if bank.away < beach + 2.0 && worn && self.drop <= STEEP {
            return Some(Skin { top: blocks.coarse_dirt, under: blocks.dirt, under_from: 1, stone_from: 4 });
        }
        let damp = bank.moss - 0.05 * (bank.away - beach).max(0.0);
        let green = bank.spray > 0.10 && self.noise(seed, 412, 5.0, 2) > 0.78 - 0.55 * damp;
        green.then(|| loose(blocks.moss, 1))
    }

    // --------- cliffs, fallen gravel, snow ---------

    fn weathered(&self, blocks: &Blocks, seed: i64, skin: Skin) -> Skin {
        use Biome::*;
        let biome = self.place.biome;
        if let Some(bank) = self.bank_skin(blocks, seed) {
            return bank;
        }
        if self.wet() || matches!(biome, SaltFlat | Mangrove | Volcano | Cave) {
            return skin;
        }
        let bare = |block, deep| Skin { top: block, under: block, under_from: 1, stone_from: deep };
        if self.place.rock > 0.0 {
            return self.rock_skin(blocks, seed, skin);
        }
        let height = f64::from(self.above_water());
        let rocky = biome == Alpine || height > 60.0;
        if self.drop > if rocky { STEEP - 1 } else { STEEP } {
            return match biome {
                Desert => bare(blocks.sandstone, 40),
                PolarIce if self.above_water() < ICE_CLIFF_TOP => {
                    bare(blocks.packed_ice, ice_land::ice_depth(self.place.warmth).max(1))
                }
                _ => bare(blocks.stone, 1),
            };
        }
        if biome == PolarIce && self.above_water() > ICE_CLIFF_TOP {
            if self.drop == STEEP - 1 && self.noise(seed, 405, 30.0, 2) > 0.5 {
                return Skin { top: blocks.gravel, under: blocks.stone, under_from: 2, stone_from: 2 };
            }
            return Skin { stone_from: skin.under_from + 3, ..skin };
        }
        if rocky && self.drop == STEEP - 1 && self.noise(seed, 405, 30.0, 2) > 0.5 {
            return Skin { top: blocks.gravel, under: blocks.stone, under_from: 2, stone_from: 2 };
        }
        skin
    }

    // --------- rock tops in the ice, gravel around their foot ---------

    fn rock_skin(&self, blocks: &Blocks, seed: i64, ice: Skin) -> Skin {
        let patchy = self.noise(seed, 406, 9.0, 2);
        let gravel = Skin { top: blocks.gravel, under: blocks.stone, under_from: 3, stone_from: 3 };
        match self.place.rock {
            foot if foot < 0.02 + 0.40 * patchy => ice,
            foot if foot < 0.46 => gravel,
            _ if self.drop < STEEP - 1 && patchy > 0.55 => gravel,
            _ => Skin { top: blocks.stone, under: blocks.stone, under_from: 1, stone_from: 1 },
        }
    }

    // --------- loose snow on top ---------

    pub fn snow_y(&self, layers: &Layers) -> i32 {
        layers.ice.as_ref().map_or(self.floor, |ice| ice.top) + 1
    }

    fn thin_snow(&self, seed: i64, most: f64) -> u8 {
        let part = (self.noise(seed, 453, 13.0, 3) - 0.42) / 0.3;
        (part * most).round().clamp(0.0, most) as u8
    }

    fn ridged_snow(&self, seed: i64) -> Option<u8> {
        let crest = ice_land::wind_ridges(seed, self.x, self.z)?;
        Some((1.0 + 6.4 * crest).round().min(7.0) as u8)
    }

    fn sea_snow(&self, seed: i64, ice: &Ice) -> u8 {
        match ice.kind {
            _ if ice.top < self.water => 0,
            IceKind::Thin => 0,
            IceKind::Ridge => self.thin_snow(seed, 2.0),
            IceKind::Floe => self.ridged_snow(seed).unwrap_or(4).div_ceil(2),
            IceKind::Shelf | IceKind::Berg => self.ridged_snow(seed).unwrap_or(5),
        }
    }

    pub fn snow_layers(&self, layers: &Layers, seed: i64) -> u8 {
        use Biome::*;
        if let Some(ice) = &layers.ice {
            return self.sea_snow(seed, ice);
        }
        if layers.bridge.is_some() {
            return 0;
        }
        let biome = self.place.biome;
        let bare = matches!(biome, Desert | SaltFlat | Volcano | Coast) || self.drop > STEEP;
        let warmth = self.place.warmth - f64::from(self.above_water().max(0)) * 0.0018;
        if self.wet() || bare || warmth > LAST_SNOW {
            return 0;
        }
        let steep = f64::from(self.drop) * 0.8;
        if self.place.blue_ice {
            return self.thin_snow(seed, 1.0) * u8::from(self.noise(seed, 454, 30.0, 2) > 0.62);
        }
        if self.windswept(seed) {
            return self.thin_snow(seed, 2.0);
        }
        if self.place.rock > 0.02 + 0.40 * self.noise(seed, 406, 9.0, 2) {
            return self.thin_snow(seed, 1.0) * u8::from(self.drop < STEEP && self.noise(seed, 455, 17.0, 2) > 0.58);
        }
        if biome == PolarIce && let Some(layers) = self.ridged_snow(seed) {
            return (f64::from(layers) - steep).max(0.0) as u8;
        }
        let Depth { least, most } = air::depth(warmth);
        let waves = layered(seed, 451, f64::from(self.x) / 30.0, f64::from(self.z) / 7.0, 3);
        let patches = self.noise(seed, 452, 21.0, 3) - 0.5;
        let fade = ((LAST_SNOW - warmth) / 0.06).min(1.0);
        let deep = least + (most - least) * (waves * 1.5 - 0.35) + patches * 3.0;
        (deep * fade - steep - (1.0 - fade) * 1.5).round().clamp(0.0, 7.0) as u8
    }

    // --------- normal ground ---------

    fn skin(&self, blocks: &Blocks, seed: i64) -> Skin {
        use Biome::*;
        let thick = |least: i32, most: i32| {
            let part = ((self.noise(seed, 401, 24.0, 2) - 0.5) * 1.6 + 0.5).clamp(0.0, 0.99);
            least + (part * f64::from(most - least + 1)) as i32
        };
        let patch = self.noise(seed, 402, 38.0, 2) > 0.5;
        let skin = |top, under, under_from: i32, extra: i32| Skin {
            top,
            under,
            under_from,
            stone_from: under_from + extra,
        };
        let river_bed = if patch { blocks.gravel } else { blocks.sand };
        let edge = matches!(self.place.biome, PolarIce | Tundra | ColdDesert);
        if edge && !self.wet() && self.windswept(seed) {
            let top = if patch { blocks.gravel } else { blocks.coarse_dirt };
            return skin(top, blocks.dirt, thick(2, 3), 2);
        }
        match self.place.biome {
            Desert => skin(blocks.sand, blocks.sandstone, thick(4, 6), thick(4, 6)),
            Coast => skin(blocks.sand, blocks.sandstone, thick(4, 5), 3),
            CoralReef => skin(blocks.sand, blocks.sandstone, thick(3, 4), 3),
            Ocean => skin(river_bed, blocks.stone, thick(3, 4), 0),
            DeepSea => skin(blocks.gravel, blocks.stone, thick(2, 3), 0),
            Freshwater => skin(river_bed, blocks.dirt, thick(2, 3), 2),
            Mangrove => skin(blocks.mud, blocks.dirt, thick(4, 5), 2),
            Volcano => self.volcano_skin(blocks, seed, thick(8, 10)),
            ColdDesert => {
                let top = if patch { blocks.gravel } else { blocks.coarse_dirt };
                skin(top, blocks.dirt, thick(3, 4), 2)
            }
            PolarIce if self.wet() => skin(blocks.gravel, blocks.stone, thick(2, 3), 0),
            PolarIce if self.place.blue_ice => skin(blocks.blue_ice, blocks.packed_ice, thick(4, 6), 22),
            PolarIce => {
                let ice = ice_land::ice_depth(self.place.warmth);
                skin(blocks.snow, blocks.packed_ice, thick(2, 3), ice)
            }
            SaltFlat => self.salt_skin(blocks, seed, patch),
            Cave => skin(blocks.stone, blocks.stone, 1, 0),
            _ if self.wet() => skin(blocks.dirt, blocks.dirt, 1, thick(3, 5)),
            _ => skin(blocks.grass, blocks.dirt, 1, thick(3, 5)),
        }
    }

    // --------- salt flat ---------

    fn salt_skin(&self, blocks: &Blocks, seed: i64, patch: bool) -> Skin {
        let mud_deep = 3 + i32::from(self.noise(seed, 401, 24.0, 2) > 0.5);
        let skin = |top, under, under_from, stone_from| Skin { top, under, under_from, stone_from };
        match self.place.salt {
            Some(SaltGround::Salt { .. }) => {
                let lump = self.lump();
                skin(blocks.salt, blocks.mud, 1 + lump, 1 + lump + mud_deep)
            }
            Some(SaltGround::Sand) => skin(blocks.sand, blocks.sandstone, 4, 7),
            Some(SaltGround::Rock) if self.drop > 1 => skin(blocks.stone, blocks.stone, 1, 1),
            Some(SaltGround::Rock) if patch => skin(blocks.gravel, blocks.stone, 1, 1),
            Some(SaltGround::Rock) if self.above_water() > 4 => {
                skin(blocks.stone, blocks.stone, 1, 1)
            }
            Some(SaltGround::CoarseDirt | SaltGround::Rock) => {
                skin(blocks.coarse_dirt, blocks.dirt, 1, 4)
            }
            _ => skin(blocks.dirt, blocks.mud, 2, 1 + mud_deep),
        }
    }

    fn lump(&self) -> i32 {
        (self.above_water() - FLAT as i32).max(0)
    }

    pub fn salt_look(&self, seed: i64, y: i32) -> Option<(String, bool)> {
        let Some(SaltGround::Salt { wet }) = self.place.salt else {
            return None;
        };
        let lump = self.lump();
        match self.floor - y {
            deep if deep < 0 || deep > lump => None,
            deep if deep < lump => Some((CLEAN.into(), false)),
            _ if lump > 0 => Some(("0".into(), wet)),
            _ => Some((ridge(seed, self.x, self.z).to_string(), wet)),
        }
    }

    // --------- volcano ---------

    fn volcano_skin(&self, blocks: &Blocks, seed: i64, deep: i32) -> Skin {
        use VolcanoGround::*;
        let patch = self.noise(seed, 441, 7.0, 2);
        let (top, top_deep) = match self.place.volcano {
            Some(Soil) => (blocks.coarse_dirt, 3),
            Some(Ash) => (blocks.tuff, 3),
            Some(Core) if patch < 0.40 => (blocks.tuff, 2),
            Some(Dome { seam: true, hot: true }) => (blocks.magma, 1),
            Some(Dome { hot: true, .. }) if patch < 0.55 => (blocks.blackstone, 1),
            Some(Dome { seam: false, hot: false }) if patch < 0.62 => (blocks.tuff, 2),
            Some(Scoria { .. }) if self.drop <= STEEP => (blocks.scoria, 4),
            Some(OldLava { seam: true }) => (blocks.blackstone, 1),
            Some(Pit) if patch > 0.70 => (blocks.magma, 1),
            Some(Pit) if patch < 0.40 => (blocks.blackstone, 1),
            Some(Vent) if patch > 0.76 => (blocks.sulfur, 1),
            Some(Vent) if patch < 0.34 => (blocks.scoria, 2),
            Some(Lava { .. }) => (blocks.magma, 1),
            _ if self.drop > 1 => (blocks.basalt, 0),
            _ => (blocks.basalt, 1),
        };
        let stone_from = deep + 2 + (self.above_water() - 12).max(0);
        Skin { top, under: blocks.basalt, under_from: top_deep, stone_from }
    }

    // --------- lava hardens into dark plates, and glows only between them ---------

    fn lava_crust(&self, blocks: &Blocks, seed: i64) -> Option<BlockKey> {
        let Some(VolcanoGround::Lava { open }) = self.place.volcano.filter(|_| self.place.lava) else {
            return None;
        };
        let [x, z] = [self.x, self.z].map(f64::from);
        let bend = |salt| 5.0 * (self.noise(seed, salt, 11.0, 2) - 0.5);
        let edge = plates(seed, 447, (x + bend(449)) / 10.0, (z + bend(450)) / 10.0) * 10.0;
        let hot = 0.5 + 2.6 * open * open;
        match edge {
            _ if edge < hot => None,
            _ if edge < hot + 1.0 && random(seed, 451, self.x, self.z) < 0.55 => Some(blocks.magma),
            _ => Some(blocks.blackstone),
        }
    }

    // --------- red gravel where it fell hot, dark further away ---------

    pub fn is_dark_scoria(&self, y: i32) -> bool {
        self.floor - y < 4 && self.place.volcano == Some(VolcanoGround::Scoria { red: false })
    }

    // --------- ice on the sea ---------

    fn sea_ice(&self, seed: i64) -> Option<Ice> {
        use Biome::*;
        if !self.wet() || !matches!(self.place.biome, PolarIce | Ocean | DeepSea) {
            return None;
        }
        let depth = f64::from(self.water - self.floor);
        let SeaIce { kind, above, below } =
            ice_sea::sea_ice(seed, self.x, self.z, self.place.warmth, depth)?;
        let top = self.water + above;
        let snow_from = match kind {
            IceKind::Shelf => top - 2,
            IceKind::Berg if above > 1 && self.noise(seed, 407, 12.0, 2) > 0.35 => top - 1,
            _ => top + 1,
        };
        Some(Ice { kind, top, snow_from, ice_to: (self.water - below).max(self.floor + 1) })
    }
}

// --------- block at a height ---------

impl Layers {
    pub fn block(&self, blocks: &Blocks, column: &Column, seed: i64, y: i32) -> BlockKey {
        let deep = column.floor - y;
        if deep >= 6 && self.is_worn_out(column, seed, y) {
            return blocks.air;
        }
        if let Some(block) = magma_block(blocks, column, seed, y) {
            return block;
        }
        match deep {
            ..0 => self.above_floor(blocks, column, y),
            _ if deep == self.skin.under_from && self.skin.top == blocks.salt => {
                blocks.salted_dirt
            }
            _ if deep < self.skin.under_from => self.skin.top,
            _ if deep < self.skin.stone_from && self.volcano => volcano_rock(blocks, column, seed, y),
            _ if deep < self.skin.stone_from => self.skin.under,
            _ if self.is_fallen(seed, column, y) => blocks.cobblestone,
            _ if self.is_mossy(column, seed, y) => blocks.mossy_stone,
            _ if is_hard(column, seed, y) => blocks.hard_stone,
            _ => blocks.stone,
        }
    }

    fn is_mossy(&self, column: &Column, seed: i64, y: i32) -> bool {
        if self.moss <= 0.0 || y < SEA_Y || column.floor - y > 60 {
            return false;
        }
        let [x, y, z] = [column.x, y, column.z].map(f64::from);
        let clump = layered(seed, 413, (x + 0.6 * z) / 4.0, (y + 0.8 * z) / 5.0, 2);
        let damp = self.face.is_some_and(|face| y - f64::from(SEA_Y) <= face.roof + 1.0);
        clump > 0.80 - 0.45 * self.moss - if damp { 0.10 } else { 0.0 }
    }

    // --------- behind falling water: a hollow, and soft layers worn back ---------

    fn is_worn_out(&self, column: &Column, seed: i64, y: i32) -> bool {
        let Some(face @ Face { back, foot, top, .. }) = self.face else {
            return false;
        };
        let level = f64::from(y - SEA_Y);
        let in_pool = f64::from(column.floor - SEA_Y) < top;
        if in_pool && column.place.bank.is_some_and(|bank| bank.stone) {
            return false;
        }
        if level <= foot || level > top - 2.0 {
            return false;
        }
        let along = f64::from(column.x + column.z) / 26.0;
        let soft = layered(seed, 414, level / 7.0, along, 1);
        let hollow = back < hollow_depth(&face, seed, [column.x, y, column.z]);
        hollow && !self.is_fallen(seed, column, y) || back < 4.5 * (soft - 0.45)
    }

    // --------- broken rock on the floor of the hollow ---------

    fn is_fallen(&self, seed: i64, column: &Column, y: i32) -> bool {
        let Some(face) = self.face.filter(|face| face.roof > face.foot) else {
            return false;
        };
        let up = y - SEA_Y - face.foot as i32;
        let heap = column.noise(seed, 417, 2.6, 1);
        face.back > 1.0 && (up == 1 && heap > 0.56 || up == 2 && heap > 0.74)
    }

    pub fn bottom(blocks: &Blocks) -> BlockKey {
        blocks.bedrock
    }

    pub fn top(&self, column: &Column) -> i32 {
        let ground = column.floor.max(column.water).max(column.fall_from);
        let ground = self.bridge.map_or(ground, |bridge| bridge.max(ground));
        self.ice.as_ref().map_or(ground, |ice| ice.top.max(ground))
    }

    fn above_floor(&self, blocks: &Blocks, column: &Column, y: i32) -> BlockKey {
        if let Some(ice) = self.ice.as_ref().filter(|ice| y <= ice.top && y >= ice.ice_to) {
            return match ice.kind {
                IceKind::Thin => blocks.brittle_ice,
                _ if y >= ice.snow_from => blocks.snow,
                _ => blocks.packed_ice,
            };
        }
        if self.bridge == Some(y) {
            return blocks.powder_snow;
        }
        match y {
            _ if y > column.water && y <= column.fall_from => blocks.water,
            _ if y > column.water => blocks.air,
            _ if column.place.lava && y == column.water => self.crust.unwrap_or(blocks.lava),
            _ if column.place.lava => blocks.lava,
            _ if y == column.water && self.river_ice => blocks.ice,
            _ => blocks.water,
        }
    }
}

// --------- pipes and chambers under a volcano ---------

fn magma_block(blocks: &Blocks, column: &Column, seed: i64, y: i32) -> Option<BlockKey> {
    let magma = column.place.magma.filter(|_| y <= column.floor)?;
    let melt = magma.at(y - SEA_Y, column.above_water(), column.drop)?;
    Some(match melt {
        Melt::Lava => blocks.lava,
        Melt::Open => blocks.air,
        Melt::Frozen => blocks.basalt,
        Melt::Hot if random(seed, 452 + y as u64, column.x, column.z) < 0.7 => blocks.magma,
        Melt::Hot => blocks.basalt,
    })
}

// --------- a volcano is built up of lava, ash and gravel, one on top of the other ---------

fn volcano_rock(blocks: &Blocks, column: &Column, seed: i64, y: i32) -> BlockKey {
    let along = f64::from(column.x + column.z) / 90.0;
    let layer = layered(seed, 445, f64::from(y) / 4.5 + 1.4 * column.noise(seed, 446, 40.0, 2), along, 1);
    match layer {
        ..0.24 => blocks.tuff,
        0.80.. if column.place.volcano != Some(VolcanoGround::Core) => blocks.scoria,
        _ => blocks.basalt,
    }
}

// --------- hard layers stand out as ledges, soft ones are worn deep, the roof closes slowly ---------

fn hollow_depth(face: &Face, seed: i64, at: [i32; 3]) -> f64 {
    let [x, y, z] = at.map(f64::from);
    let up = (y - f64::from(SEA_Y) - face.foot) / (face.roof - face.foot).max(0.01);
    if up <= 0.0 || up > 1.0 {
        return 0.0;
    }
    let soft = step(0.40, 0.60, layered(seed, 415, y / 2.1, (x + z) / 30.0, 1));
    let rough = layered(seed, 416, (x + 0.7 * y) / 2.8, (z - 0.7 * y) / 2.8, 1) - 0.5;
    let side = 1.0 - (face.away / HOLLOW_SIDE).clamp(0.0, 1.0);
    (mix_to(2.4, 5.2, soft) + 1.4 * (1.0 - up) + 3.0 * rough) * side * (1.0 - 0.6 * up.powi(3))
}

fn is_hard(column: &Column, seed: i64, y: i32) -> bool {
    let above = y - HARD_STONE_TOP;
    let chance = 0.5 - f64::from(above) / 8.0;
    chance >= 1.0 || random(seed, 404 + above.unsigned_abs() as u64 % 64, column.x, column.z) < chance
}
