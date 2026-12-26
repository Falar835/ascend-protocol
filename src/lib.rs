mod network;

mod crafting {
    pub mod recipe_list;
    pub mod vanilla_recipes;
}

mod finds {
    pub mod ground_finds;
}

mod ground {
    pub mod clicks;
    pub mod hold;
    pub mod drawing;
    pub mod pile;
    pub mod placed_items;
    pub mod placing;
    pub mod room;
    pub mod surface;
}

mod intro {
    pub mod camera;
    pub mod intro;
}

mod inventory {
    pub mod hotbar;
    pub mod inventory;
    pub mod inventory_page;
    pub mod item_menu;
    pub mod sorting;
    pub mod storage;
    pub mod tool_row;
    pub mod weight;
}

mod items {
    pub mod mod_items;
    pub mod mod_label;
}

mod mining {
    pub mod gravel;
    pub mod speed;
    pub mod tools;
}

mod player {
    pub mod chip;
    pub mod climb;
    pub mod lock;
    pub mod monkey;
    pub mod pose;
    pub mod skin;
}

mod salt {
    pub mod salt_blocks;
}

mod skills {
    pub mod skill_page;
    pub mod skills;
}

mod snow {
    pub mod air;
    pub mod falling_snow;
    pub mod snow_blocks;
    pub mod walking;
    pub mod weather;
}

mod table {
    pub mod carving;
    pub mod crude_table;
    pub mod recipes;
    pub mod striking;
    pub mod woods;
}

mod tools {
    pub mod crude_axe;
    pub mod knapping;
}

mod trees {
    pub mod effort;
    pub mod falling;
    pub mod leaf_drops;
    pub mod landing;
    pub mod tilt;
    pub mod tree;
}

mod ui {
    pub mod canvas;
    pub mod desktop;
    pub mod entry;
    pub mod frame;
    pub mod icon;
    pub mod layout;
    pub mod menu;
    pub mod panel;
    pub mod settings;
    pub mod window;
}

mod vanilla {
    pub mod mobs;
    pub mod portals;
    pub mod structures;
}

mod volcano {
    pub mod scoria;
}

mod water {
    pub mod poured;
}

mod world {
    pub mod ascend_world;
    pub mod biomes;
    pub mod climate;
    pub mod current;
    pub mod foam;
    pub mod foam_lines;
    pub mod ground_layers;
    pub mod ice_land;
    pub mod ice_sea;
    pub mod interior;
    pub mod land;
    pub mod land_shape;
    pub mod mountains;
    pub mod noise;
    pub mod place;
    pub mod rivers;
    pub mod salt_flat;
    pub mod river_bank;
    pub mod spray;
    pub mod stream_bed;
    pub mod stream_levels;
    pub mod streams;
    pub mod cones;
    pub mod forms;
    pub mod gas;
    pub mod landmarks;
    pub mod lava_flows;
    pub mod magma;
    pub mod volcanoes;
}

use mod_api::*;
use std::sync::Mutex;
use crafting::vanilla_recipes;
use finds::ground_finds;
use ground::{clicks, hold, placed_items, placing};
use intro::camera;
use inventory::hotbar;
use items::{mod_items, mod_label};
use mining::{gravel, speed};
use player::{climb, lock, monkey, pose};
use salt::salt_blocks;
use snow::{air, falling_snow, snow_blocks, walking, weather};
use table::crude_table;
use trees::{effort, falling, landing, leaf_drops};
use ui::window;
use vanilla::{mobs, portals, structures};
use volcano::scoria;
use water::poured;
use world::{ascend_world, current, foam, foam_lines, gas, interior, spray};

#[derive(Default)]
struct Mod {
    pose: pose::Pose,
    window: window::Window,
    intro: intro::intro::Intro,
    monkey: monkey::Monkey,
    climb: climb::Climb,
    hold: hold::Hold,
    interior: interior::Interior,
    falling: falling::Falling,
    effort: effort::Effort,
    walking: walking::Walking,
    falling_snow: falling_snow::FallingSnow,
    spray: spray::Spray,
    gas: gas::Gas,
    foam: foam::Foam,
    foam_lines: foam_lines::FoamLines,
    screen_block: lock::ScreenBlock,
    players: Mutex<Vec<u128>>,
}

impl Mod {
    fn locked(&self) -> bool {
        self.intro.time().is_some()
    }

    fn cancel_if_locked(&self) -> Flow {
        if self.locked() {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }
}

#[mod_api::horizon_mod]
impl Hooks for Mod {
    // --------- setup ---------

    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        network::register(registrar);
        ascend_world::register(registrar);
        placed_items::register(registrar);
        ground_finds::register(registrar);
        crude_table::register(registrar);
        salt_blocks::register(registrar);
        snow_blocks::register(registrar);
        foam::register(registrar);
    }

    fn blocks(&self, _: &RegistrationContext, event: &mut BlocksEvent<'_>) {
        placed_items::declare(event);
        ground_finds::declare(event);
        crude_table::declare(event);
        salt_blocks::declare(event);
        snow_blocks::declare(event);
        scoria::declare(event);
    }

    fn items(&self, _: &RegistrationContext, event: &mut ItemsEvent<'_>) {
        mod_items::declare(event);
    }

    fn item_tooltip(&self, host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
        mod_label::add_to_tooltip(host, event);
    }

    // --------- running water ---------

    fn register_particle_providers(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterParticleProvidersEvent<'_>,
    ) {
        foam::register_drift(event);
    }

    fn fluid_flow(&self, _: &dyn LoopContext, event: &mut FluidFlowEvent<'_>) {
        current::carry(event);
    }

    fn entity_tick_listened(&self, _: &mut dyn ServerHost, event: &mut EntityTickListenedEvent) {
        event.listened = true;
    }

    fn entity_tick_post(&self, host: &mut dyn ServerHost, event: &mut EntityTickPostEvent<'_>) {
        current::carry_animal(host, event);
    }

    // --------- poured water ---------

    fn server_started(&self, host: &mut dyn ServerHost, _: &mut ServerStartedEvent) {
        poured::load(host);
    }

    fn bucket_empty(&self, host: &mut dyn ServerHost, event: &mut BucketEmptyEvent<'_>) -> Flow {
        poured::pour(host, event);
        Flow::Continue
    }

    fn fill_bucket(&self, _: &mut dyn ServerHost, event: &mut FillBucketEvent<'_>) -> Flow {
        poured::scoop(event);
        Flow::Continue
    }

    fn entity_place(&self, host: &mut dyn ServerHost, event: &mut EntityPlaceEvent) -> Flow {
        poured::place(host, event);
        Flow::Continue
    }

    fn create_fluid_source(&self, _: &dyn LevelHost, event: &mut CreateFluidSourceEvent) {
        poured::refill(event);
    }

    // --------- recipes ---------

    fn data_pack_files(&self, _: &mut dyn ServerHost, event: &mut DataPackFilesEvent<'_>) {
        vanilla_recipes::turn_off(event);
        structures::turn_off(event);
    }

    // --------- block drops ---------

    fn loot_table_load(&self, _: &dyn DataLoadContext, event: &mut LootTableLoadEvent<'_>) {
        leaf_drops::remove_apples(event);
        gravel::remove_flint(event);
    }

    // --------- mobs ---------

    fn entity_join_level(
        &self,
        host: &mut dyn ServerHost,
        event: &mut EntityJoinLevelEvent<'_>,
    ) -> Flow {
        mobs::keep_out(host, event)
    }

    // --------- portals ---------

    fn portal_spawn(&self, _: &dyn LevelHost, _: &mut PortalSpawnEvent) -> Flow {
        Flow::Cancel
    }

    fn entity_travel_to_dimension(
        &self,
        _: &mut dyn ServerHost,
        event: &mut EntityTravelToDimensionEvent<'_>,
    ) -> Flow {
        portals::stay_home(event)
    }

    // --------- mining ---------

    fn player_break_speed(&self, host: HostSide, event: &mut PlayerBreakSpeedEvent) -> Flow {
        speed::change(&host, &self.effort, event)
    }

    // --------- keys ---------

    fn input_key(&self, host: &mut dyn ClientHost, event: &mut InputKeyEvent<'_>) {
        if self.locked() || !host.playing() || host.mod_screen().is_some() {
            return self.hold.stop();
        }
        match (event.key, event.action) {
            ("key.keyboard.g", KeyAction::Press) => self.window.request_open(&self.pose),
            ("key.keyboard.v", action) => self.hold.key(action, event.modifiers),
            _ => {}
        }
    }

    fn client_tick_pre(&self, host: &mut dyn ClientHost, _: &mut ClientTickPreEvent) {
        self.window.tick(host, &self.pose);
        self.intro.tick(host, &self.pose);
        self.monkey.tick(host);
        self.foam.tick(host);
        self.foam_lines.tick(host);
        hotbar::keep_right_hand(host);
        self.screen_block.take_pointer_back(host);
        if let Some(amount) = self.hold.tick() {
            placing::request(host, amount);
        }
    }

    // --------- block clicks ---------

    fn right_click_block(&self, side: HostSide, event: &mut RightClickBlockEvent<'_>) -> Flow {
        clicks::answer(side, event)
    }

    // --------- trees ---------

    fn break_block(&self, host: &mut dyn ServerHost, event: &mut BreakBlockEvent<'_>) -> Flow {
        self.falling.cut(host, event.pos, event.state);
        Flow::Continue
    }

    fn level_tick_post(&self, side: HostSide, event: &mut LevelTickPostEvent) {
        if let HostSide::Server(host) = side {
            self.falling.tick(host, event.level);
            poured::save(host);
        }
    }

    fn server_stopping(&self, host: &mut dyn ServerHost, _: &mut ServerStoppingEvent) {
        self.falling.finish_all(host);
        air::remember_seed(None);
        poured::save(host);
        poured::forget();
    }

    // --------- snow ---------

    fn render_weather(&self, _: &mut dyn ClientHost, _: &mut RenderWeatherEvent<'_>) -> Flow {
        self.falling_snow.hides_rain()
    }

    fn tick_weather_effects(
        &self,
        _: &mut dyn ClientHost,
        _: &mut TickWeatherEffectsEvent<'_>,
    ) -> Flow {
        self.falling_snow.hides_rain()
    }

    fn render_level_stage(&self, host: &dyn ClientHost, event: &mut RenderLevelStageEvent<'_>) {
        self.falling_snow.draw(host, event);
        self.spray.draw(host, event);
        self.gas.draw(host, event);
        self.foam_lines.draw(host, event);
    }

    fn render_fog(&self, host: &dyn ClientHost, event: &mut RenderFogEvent<'_>) {
        self.falling_snow.fog(host, event);
    }

    // --------- player model ---------

    fn render_hand(&self, _: &dyn ClientHost, event: &mut RenderHandEvent<'_, '_>) -> Flow {
        if self.locked() {
            return Flow::Cancel;
        }
        self.monkey.draw_hand(event, self.pose.progress())
    }

    fn resolve_player_skin(&self, _: &dyn ClientHost, event: &mut ResolvePlayerSkinEvent<'_>) {
        self.monkey.wear_skin(event);
    }

    fn render_player_post(&self, _: &dyn ClientHost, event: &mut RenderPlayerPostEvent<'_>) {
        if event.who.local {
            self.intro.follow_body(event.player.body_yaw);
        }
        let raised = self.pose.progress() > 0.0;
        let chip = self.intro.chip().or(raised.then(Default::default));
        self.monkey.draw_extras(event, chip);
    }

    fn living_model_posed(&self, _: &dyn LoopContext, event: &mut LivingModelPosedEvent<'_>) {
        self.climb.apply_to_model(event);
        self.pose.apply_to_model(event);
    }

    // --------- climbing ---------

    fn movement_input(&self, _: &dyn ClientHost, event: &mut MovementInputEvent) {
        if self.locked() {
            lock::stop_movement(event);
        }
        self.climb.read_input(event);
        self.walking.slow_down(event);
    }

    fn player_tick_pre(&self, host: HostSide, event: &mut PlayerTickPreEvent) {
        if let HostSide::Client(host) = host {
            self.climb.tick_client(host, event.player);
            self.walking.feel(host);
            self.falling_snow.look(host);
            self.spray.look(host);
            self.gas.look(host);
            if self.locked() {
                lock::hold_still(host, event.player, self.climb.gripping());
            }
        }
    }

    // --------- control lock ---------

    fn key_mapping_pre(&self, _: &mut dyn ClientHost, event: &mut KeyMappingPreEvent<'_>) -> Flow {
        if event.pressed && hotbar::is_slot_key(event.mapping) {
            Flow::Cancel
        } else if event.pressed {
            self.cancel_if_locked()
        } else {
            Flow::Continue
        }
    }

    fn mouse_scrolling(&self, host: &mut dyn ClientHost, _: &mut MouseScrollingEvent) -> Flow {
        if host.playing() {
            return Flow::Cancel;
        }
        self.cancel_if_locked()
    }

    fn player_turn(&self, _: &dyn ClientHost, _: &mut PlayerTurnEvent) -> Flow {
        self.cancel_if_locked()
    }

    fn client_click_input(
        &self,
        _: &mut dyn ClientHost,
        event: &mut ClientClickInputEvent,
    ) -> Option<ClickInput> {
        self.hold.stop_on_click(&event.vanilla);
        self.locked().then(|| lock::without_clicks(event.vanilla))
    }

    fn screen_opening(
        &self,
        _: &dyn ClientHost,
        event: &mut ScreenOpeningEvent<'_>,
    ) -> Option<ScreenOpening> {
        let id = event.new.id;
        let blocked = lock::is_normal_inventory(id) || (self.locked() && lock::blocks_screen(id));
        blocked.then(|| self.screen_block.cancel())
    }

    // --------- cutscene ---------

    fn camera_detached(&self, _: &dyn ClientHost, _: &mut CameraDetachedEvent) -> Option<bool> {
        self.intro.time().map(|_| true)
    }

    fn camera_pose(&self, host: &dyn ClientHost, event: &mut CameraPoseEvent<'_>) {
        self.intro.move_camera(host, event);
    }

    fn compute_fov(&self, _: &dyn ClientHost, event: &mut ComputeFovEvent) {
        if self.locked() {
            event.degrees = camera::FOV;
        }
    }

    fn gui_layer_pre(&self, host: &dyn ClientHost, event: &mut GuiLayerPreEvent<'_>) -> Flow {
        if event.layer == "minecraft:crosshair" && (self.locked() || window::is_open(host)) {
            return Flow::Cancel;
        }
        if event.layer == "minecraft:hotbar" && !hotbar::is_spectator(host) {
            hotbar::draw(host, &mut *event.draw);
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn render_gui_post(&self, _: &dyn ClientHost, event: &mut RenderGuiPostEvent<'_>) {
        self.intro.draw(&mut *event.draw);
    }

    // --------- screens ---------

    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        self.window.draw(host, event);
    }

    fn screen_mouse_button_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonPressedPreEvent<'_>,
    ) -> Flow {
        let (at, button, modifiers) = (event.screen.mouse, event.button, event.modifiers);
        self.window
            .press_mouse(host, at, button, |w| w.mouse_pressed(host, at, button, modifiers))
    }

    fn screen_mouse_button_released_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonReleasedPreEvent<'_>,
    ) -> Flow {
        let button = event.button;
        self.window.release_mouse(host, event.screen.mouse, button);
        self.window.input(host, |w| w.mouse_released(button))
    }

    fn screen_mouse_scrolled_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseScrolledPreEvent<'_>,
    ) -> Flow {
        self.window.scroll(host, event.screen.mouse, event.scroll[1])
    }

    fn screen_key_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenKeyPressedPreEvent<'_>,
    ) -> Flow {
        self.window.press_key(host, event.key, event.modifiers)
    }

    fn screen_char_typed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenCharTypedPreEvent<'_>,
    ) -> Flow {
        self.window.type_letter(host, event.c)
    }

    // --------- world start ---------

    fn player_logged_in(&self, host: &mut dyn ServerHost, event: &mut PlayerLoggedInEvent<'_>) {
        self.intro.greet(host, event.player);
        landing::clean_leftovers(host, event.player);
        let mut players = self.players.lock().unwrap();
        if !players.contains(&event.player) {
            players.push(event.player);
        }
    }

    fn client_player_logging_out(
        &self,
        _: &mut dyn ClientHost,
        _: &mut ClientPlayerLoggingOutEvent,
    ) {
        self.intro.cancel(&self.pose);
    }

    // --------- inventory ---------

    fn item_picked_up(&self, host: &mut dyn ServerHost, event: &mut ItemPickedUpEvent<'_>) {
        inventory::inventory::check_pickup(host, event);
    }

    fn player_switch_hotbar_slot_pre(
        &self,
        _: &mut dyn ServerHost,
        event: &mut PlayerSwitchHotbarSlotPreEvent,
    ) -> Flow {
        if event.new_slot == inventory::inventory::RIGHT_HAND as i32 {
            Flow::Continue
        } else {
            Flow::Cancel
        }
    }

    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        if !matches!(event.phase, ServerTickPhase::ServerTickEnd { .. }) {
            return;
        }
        current::tick();
        let players = self.players.lock().unwrap().clone();
        for player in players {
            inventory::inventory::tidy(host, player);
            self.climb.tick_server(host, player);
            self.walking.press(host, player);
        }
        weather::tick(host, &self.players.lock().unwrap().clone());
        self.intro.remember(host);
        self.interior.tick(host);
    }

    // --------- commands ---------

    fn register_commands(&self, _: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        for usage in [
            "ascend enter",
            "ascend leave",
            "ascend skills reset",
        ] {
            event.commands.push(Command::new(usage));
        }
    }

    fn run_mod_command(&self, host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
        let words: Vec<&str> = event.command.literals.iter().map(String::as_str).collect();
        let CommandSource::Player { player, .. } = event.source else {
            return Flow::Continue;
        };
        let Some(uuid) = player.entity().uuid(host) else {
            return Flow::Continue;
        };
        let answer = match words.as_slice() {
            ["ascend", "enter"] => self.interior.enter(host, uuid),
            ["ascend", "leave"] => self.interior.leave(host, uuid),
            ["ascend", "skills", "reset"] => {
                skills::skills::forget_all(host, uuid);
                "Skills reset"
            }
            _ => return Flow::Continue,
        };
        let _ = player.tell(host, Text::literal(answer));
        Flow::Cancel
    }
}
