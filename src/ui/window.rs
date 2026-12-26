use crate::ui::canvas::Canvas;
use crate::ui::entry::{ENTRIES, Entry};
use crate::inventory::inventory::{LEFT_HAND, RIGHT_HAND, STORAGE};
use crate::inventory::inventory_page::{self, Bag};
use crate::inventory::item_menu::{self, AMOUNT_LENGTH, Choice, ItemMenu, Part, Parts, Step, Task};
use crate::inventory::sorting::{self, SORTS, SortBy, Sorting};
use crate::inventory::storage::{self, Storage};
use crate::inventory::tool_row::{self, SEARCH_LENGTH, Typed};
use crate::ui::desktop::Desktop;
use crate::ui::frame::{Frame, Grip};
use crate::ui::layout::{self, Layout, RADIUS, SMALL_RADIUS, around, contains, on_screen, shared};
use crate::ui::menu;
use crate::network::{self, Order};
use crate::player::pose::Pose;
use crate::ui::settings::Settings;
use crate::skills::skill_page;
use crate::skills::skills::{self, Known, SHOWN, SKILLS};
use mod_api::client::widgets::{Button, Outcome, TextField, WidgetId, Widgets};
use mod_api::{ClientHost, Flow, ItemStack, ScreenRenderPostEvent, Text};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

const ID: &str = "ascend_protocol";
const LEFT_BUTTON: i32 = 0;
const RIGHT_BUTTON: i32 = 1;
const DRAGGED_SIZE: f32 = 20.0;
const ESCAPE: &str = "key.keyboard.escape";
const TAB: &str = "key.keyboard.tab";
const BLINK_MS: u64 = 500;

#[derive(Clone, Copy, PartialEq)]
enum Action {
    Choose(Entry),
    Close(Entry),
    Shrink,
    Grow,
    Slot(u32),
    Menu(Part),
    Search,
    Sort(SortBy),
    Learn(usize),
}

struct Screen {
    widgets: Widgets,
    buttons: Vec<(WidgetId, Action)>,
    search: WidgetId,
    amount: WidgetId,
}

#[derive(Clone, Copy)]
struct Area {
    window: Option<Entry>,
    action: Action,
    rect: [f32; 4],
}

#[derive(Default)]
pub struct Window {
    screen: Mutex<Option<Screen>>,
    desktop: Mutex<Desktop>,
    layout: Mutex<Layout>,
    areas: Mutex<Vec<Area>>,
    menu: Mutex<Option<ItemMenu>>,
    dragged: Mutex<Option<u32>>,
    orders: Mutex<Vec<Order>>,
    known: AtomicU32,
    storage: Mutex<Storage>,
    order: Mutex<Vec<u32>>,
    sorting: Mutex<Option<Sorting>>,
    searching: AtomicBool,
    row: AtomicU32,
    settings: Settings,
    opening: AtomicBool,
    closing: AtomicBool,
    shown: AtomicBool,
}

impl Window {
    // --------- open and close ---------

    pub fn request_open(&self, pose: &Pose) {
        pose.raise();
        self.opening.store(true, Ordering::Relaxed);
    }

    pub fn tick(&self, host: &mut dyn ClientHost, pose: &Pose) {
        if self.opening.load(Ordering::Relaxed) && pose.is_up() {
            self.opening.store(false, Ordering::Relaxed);
            *self.screen.lock().unwrap() = None;
            self.let_go();
            self.settings.load(host);
            self.load_places(host);
            self.shown.store(host.mod_screen_open(ID), Ordering::Relaxed);
        }
        if self.closing.swap(false, Ordering::Relaxed) {
            host.mod_screen_close(ID);
        }
        if self.shown.load(Ordering::Relaxed) && !is_open(host) {
            self.shown.store(false, Ordering::Relaxed);
            pose.lower();
        }
        for order in std::mem::take(&mut *self.orders.lock().unwrap()) {
            network::send(host, order);
        }
        if let Some(uuid) = host.local_player().and_then(|player| player.entity().known_uuid(host)) {
            self.known.store(skills::known(host, uuid).0, Ordering::Relaxed);
            if is_open(host) && let Some(storage) = storage::saved(host, uuid) {
                *self.storage.lock().unwrap() = storage;
            }
        }
    }

    fn load_places(&self, host: &dyn ClientHost) {
        let mut desktop = self.desktop.lock().unwrap();
        desktop.release();
        desktop.load(host);
    }

    fn show(&self, entry: Entry) {
        self.desktop.lock().unwrap().show(entry);
    }

    fn close(&self, entry: Entry) {
        self.desktop.lock().unwrap().close(entry);
        if entry == Entry::Inventory {
            self.let_go();
        }
    }

    fn let_go(&self) {
        self.close_menu();
        *self.dragged.lock().unwrap() = None;
    }

    fn at(&self, mouse: [f32; 2]) -> Option<Entry> {
        let layout = *self.layout.lock().unwrap();
        self.desktop.lock().unwrap().at(mouse, layout).map(|frame| frame.entry)
    }

    fn known(&self) -> Known {
        Known(self.known.load(Ordering::Relaxed))
    }

    fn with_bag<R>(&self, read: impl FnOnce(Bag<'_>) -> R) -> R {
        let layout = *self.layout.lock().unwrap();
        let size = self.desktop.lock().unwrap().frame(Entry::Inventory, layout).size;
        let storage = &*self.storage.lock().unwrap();
        let row = self.row.load(Ordering::Relaxed);
        let order = &*self.order.lock().unwrap();
        let searching = self.searching.load(Ordering::Relaxed);
        read(Bag { storage, limits: self.known().limits(), order, searching, row, size })
    }

    // --------- sort and search ---------

    fn sort(&self, host: &dyn ClientHost, by: SortBy) {
        let mut last = self.sorting.lock().unwrap();
        let sorting = Sorting::pressed(*last, by);
        *last = Some(sorting);
        let order = sorting::sorted(host, &self.storage.lock().unwrap(), sorting);
        self.order(Order::Arrange { order });
        self.show_from_top();
    }

    fn show_from_top(&self) {
        self.row.store(0, Ordering::Relaxed);
        self.close_menu();
    }

    fn typed(&self, host: &dyn ClientHost, field: fn(&Screen) -> WidgetId) -> Typed {
        let screen = self.screen.lock().unwrap();
        let Some(screen) = screen.as_ref() else {
            return Typed::default();
        };
        let (widgets, field) = (&screen.widgets, field(screen));
        Typed {
            edit: widgets.text_field(field).map(|field| field.edit.clone()).unwrap_or_default(),
            focused: widgets.focused() == Some(field),
            caret: host.millis() / BLINK_MS % 2 == 0,
        }
    }

    fn arrange(&self, host: &dyn ClientHost, search: &str) {
        let searching = !search.trim().is_empty();
        let order = match searching {
            true => sorting::found(host, &self.storage.lock().unwrap(), search),
            false => Vec::new(),
        };
        *self.order.lock().unwrap() = order;
        self.searching.store(searching, Ordering::Relaxed);
    }

    fn is_typing(&self) -> bool {
        let screen = self.screen.lock().unwrap();
        let amount = self.asks_amount();
        let typing = |screen: &Screen| {
            let focused = screen.widgets.focused();
            focused == Some(screen.search) || (amount && focused == Some(screen.amount))
        };
        self.desktop.lock().unwrap().is_shown(Entry::Inventory) && screen.as_ref().is_some_and(typing)
    }

    fn asks_amount(&self) -> bool {
        let menu = *self.menu.lock().unwrap();
        menu.is_some_and(|menu| matches!(menu.step, Step::Amount(_)))
    }

    // --------- input ---------

    pub fn scroll(&self, host: &dyn ClientHost, mouse: [f32; 2], up: f64) -> Flow {
        if !is_open(host) || self.at(mouse) != Some(Entry::Inventory) || up == 0.0 {
            return Flow::Continue;
        }
        let last = self.with_bag(|bag| bag.last_row());
        let row = self.row.load(Ordering::Relaxed).min(last);
        let row = if up > 0.0 { row.saturating_sub(1) } else { (row + 1).min(last) };
        self.row.store(row, Ordering::Relaxed);
        self.close_menu();
        Flow::Cancel
    }

    pub fn press_mouse(
        &self,
        host: &dyn ClientHost,
        mouse: [f32; 2],
        button: i32,
        press: impl FnOnce(&mut Widgets) -> Outcome,
    ) -> Flow {
        if !is_open(host) {
            return Flow::Continue;
        }
        let window = self.at(mouse);
        if let Some(entry) = window {
            self.show(entry);
        }
        self.place_buttons(window);
        let pressed = pointed(&self.areas.lock().unwrap(), window, mouse);
        let flow = self.input(host, press);
        if pressed == Some(Action::Search) {
            self.start_typing();
        }
        if matches!(flow, Flow::Continue) {
            self.press_page(mouse, button, pressed);
        }
        flow
    }

    fn press_page(&self, mouse: [f32; 2], button: i32, pressed: Option<Action>) {
        match (pressed, button) {
            (Some(Action::Menu(_)), _) => {}
            (Some(Action::Slot(slot)), RIGHT_BUTTON) => self.toggle_menu(slot),
            (Some(Action::Slot(slot)), LEFT_BUTTON) => {
                self.close_menu();
                *self.dragged.lock().unwrap() = Some(slot);
            }
            (_, LEFT_BUTTON) => {
                self.close_menu();
                let layout = *self.layout.lock().unwrap();
                self.desktop.lock().unwrap().hold(mouse, layout);
            }
            _ => self.close_menu(),
        }
    }

    fn start_typing(&self) {
        self.close_menu();
        if let Some(Screen { widgets, search, .. }) = self.screen.lock().unwrap().as_mut()
            && let Some(field) = widgets.text_field_mut(*search)
        {
            let end = field.edit.value.chars().count();
            (field.edit.cursor, field.edit.highlight) = (end, end);
        }
    }

    pub fn release_mouse(&self, host: &dyn ClientHost, mouse: [f32; 2], button: i32) {
        if button == LEFT_BUTTON {
            self.drop_dragged(mouse);
        }
        let layout = *self.layout.lock().unwrap();
        let mut desktop = self.desktop.lock().unwrap();
        desktop.follow(mouse, layout);
        if desktop.release() {
            desktop.save(host);
        }
    }

    fn drop_dragged(&self, mouse: [f32; 2]) {
        let Some(from) = self.dragged.lock().unwrap().take() else {
            return;
        };
        let target = pointed(&self.areas.lock().unwrap(), self.at(mouse), mouse);
        if let Some(Action::Slot(to)) = target.filter(|target| *target != Action::Slot(from)) {
            self.order(Order::Move { from, to });
        }
    }

    pub fn press_key(&self, host: &dyn ClientHost, key: &str, modifiers: u32) -> Flow {
        if !is_open(host) || !self.is_typing() || key == ESCAPE {
            return Flow::Continue;
        }
        if key != TAB {
            self.input(host, |widgets| widgets.key_pressed(host, key, modifiers));
        }
        Flow::Cancel
    }

    pub fn type_letter(&self, host: &dyn ClientHost, letter: char) -> Flow {
        if !is_open(host) || !self.is_typing() {
            return Flow::Continue;
        }
        if self.asks_amount() && !letter.is_ascii_digit() {
            return Flow::Cancel;
        }
        self.input(host, |widgets| widgets.char_typed(host, letter))
    }

    pub fn input(
        &self,
        host: &dyn ClientHost,
        input: impl FnOnce(&mut Widgets) -> Outcome,
    ) -> Flow {
        if !is_open(host) {
            return Flow::Continue;
        }
        let mut screen = self.screen.lock().unwrap();
        let Some(screen) = screen.as_mut() else {
            return Flow::Continue;
        };
        let outcome = input(&mut screen.widgets);
        match outcome {
            Outcome::Pressed(id) => self.press(host, screen, id),
            Outcome::Changed(id) if id == screen.search => self.show_from_top(),
            Outcome::Submitted(id) if id == screen.amount => self.press_menu(host, screen, Part::Done),
            _ => {}
        }
        if outcome.handled() {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn press(&self, host: &dyn ClientHost, screen: &mut Screen, id: WidgetId) {
        let Some((_, action)) = screen.buttons.iter().copied().find(|(button, _)| *button == id) else {
            return;
        };
        match action {
            Action::Choose(Entry::Exit) => self.closing.store(true, Ordering::Relaxed),
            Action::Choose(entry) => self.show(entry),
            Action::Close(entry) => self.close(entry),
            Action::Shrink => self.settings.shrink(host),
            Action::Grow => self.settings.grow(host),
            Action::Menu(part) => self.press_menu(host, screen, part),
            Action::Sort(by) => self.sort(host, by),
            Action::Slot(_) | Action::Search => {}
            Action::Learn(skill) => self.order(Order::Learn { skill }),
        }
    }

    // --------- item menu ---------

    fn close_menu(&self) {
        *self.menu.lock().unwrap() = None;
    }

    fn toggle_menu(&self, slot: u32) {
        let mut menu = self.menu.lock().unwrap();
        let is_open = menu.is_some_and(|menu| menu.slot == slot);
        *menu = (!is_open).then_some(ItemMenu { slot, step: Step::Choices });
    }

    fn show_step(&self, slot: u32, step: Step) {
        *self.menu.lock().unwrap() = Some(ItemMenu { slot, step });
    }

    fn stack(&self, host: &dyn ClientHost, slot: u32) -> Option<ItemStack> {
        self.with_bag(|bag| bag.stack(host, slot))
    }

    fn press_menu(&self, host: &dyn ClientHost, screen: &mut Screen, part: Part) {
        let Some(ItemMenu { slot, step }) = *self.menu.lock().unwrap() else {
            return;
        };
        let count = self.stack(host, slot).map_or(0, |stack| stack.count());
        match (part, step) {
            (Part::Pick(Choice::Split), _) => self.ask_amount(host, screen, slot, Task::Split),
            (Part::Pick(Choice::Delete), _) => self.ask_amount(host, screen, slot, Task::Delete),
            (Part::Pick(choice), _) => self.pick(slot, choice),
            (Part::Amount(preset), Step::Amount(task)) => {
                self.use_amount(slot, task, preset.amount(task, count), count);
            }
            (Part::Done, Step::Amount(task)) => {
                let typed = screen.widgets.text_field(screen.amount);
                let amount = typed.and_then(|field| field.value().parse().ok()).unwrap_or(0);
                self.use_amount(slot, task, amount, count);
            }
            (Part::Yes, Step::Confirm(count)) => {
                self.order(Order::Delete { slot, count });
                self.close_menu();
            }
            (Part::No, _) => self.close_menu(),
            _ => {}
        }
    }

    fn ask_amount(&self, host: &dyn ClientHost, screen: &mut Screen, slot: u32, task: Task) {
        self.show_step(slot, Step::Amount(task));
        if let Some(field) = screen.widgets.text_field_mut(screen.amount) {
            field.set_value("");
        }
        screen.widgets.set_focus(host, Some(screen.amount));
    }

    fn use_amount(&self, slot: u32, task: Task, amount: u32, count: u32) {
        let amount = amount.min(task.most(count));
        if amount == 0 {
            return;
        }
        match task {
            Task::Delete => self.show_step(slot, Step::Confirm(amount)),
            Task::Split => {
                self.order(Order::Split { slot, count: amount });
                self.close_menu();
            }
        }
    }

    fn pick(&self, slot: u32, choice: Choice) {
        self.close_menu();
        match choice {
            Choice::LeftHand => self.order(Order::Move { from: slot, to: LEFT_HAND }),
            Choice::RightHand => self.order(Order::Move { from: slot, to: RIGHT_HAND }),
            Choice::Storage => self.order(Order::Move { from: slot, to: STORAGE }),
            Choice::Drop => self.order(Order::Drop { slot }),
            Choice::Split | Choice::Delete => {}
        }
    }

    fn order(&self, order: Order) {
        self.orders.lock().unwrap().push(order);
    }

    // --------- mainui ---------

    pub fn draw(&self, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        if !is_open(host) {
            return;
        }
        let mouse = event.screen.mouse;
        let size = event.draw.size();
        let layout = Layout::new(size, self.settings.percent());
        *self.layout.lock().unwrap() = layout;
        let (frames, held) = self.follow(mouse, layout);
        self.arrange(host, &self.typed(host, |screen| screen.search).edit.value);
        let canvas = &mut Canvas::new(host, &mut *event.draw);
        let menu = self.menu_parts(host, &frames);
        let areas = self.areas(canvas, layout, &frames, &menu);
        let window = self.at(mouse);
        let pointed = pointed(&areas, window, mouse).filter(|_| held.is_none());
        *self.areas.lock().unwrap() = areas;

        menu::draw_background(canvas, size);
        for (index, frame) in frames.iter().enumerate() {
            draw_covers(canvas, frame, &frames[..index]);
            canvas.move_to(frame.at, frame.scale);
            let grip = match held {
                Some((entry, grip)) => (entry == frame.entry).then_some(grip),
                None if window == Some(frame.entry) && pointed.is_none() => frame.grip(mouse),
                None => None,
            };
            let close_hovered = pointed == Some(Action::Close(frame.entry));
            menu::draw_window(canvas, frame.entry, frame.size, close_hovered, grip);
            self.draw_page(canvas, host, frame, &menu, pointed);
        }
        canvas.move_to(layout.rail(), layout.scale);
        for (entry, at) in layout::rail() {
            let hovered = pointed == Some(Action::Choose(entry));
            let open = frames.iter().any(|frame| frame.entry == entry);
            menu::draw_entry(canvas, entry, at, frames.is_empty() || hovered, hovered || open);
        }
        self.draw_dragged(canvas, host, mouse, layout.scale);
    }

    fn draw_dragged(&self, canvas: &mut Canvas, host: &dyn ClientHost, mouse: [f32; 2], scale: f32) {
        let dragged = *self.dragged.lock().unwrap();
        if let Some(stack) = dragged.and_then(|slot| self.stack(host, slot)) {
            canvas.move_to(mouse, scale);
            canvas.item(&stack, [-DRAGGED_SIZE / 2.0; 2], DRAGGED_SIZE);
        }
    }

    fn follow(&self, mouse: [f32; 2], layout: Layout) -> (Vec<Frame>, Option<(Entry, Grip)>) {
        let mut desktop = self.desktop.lock().unwrap();
        desktop.follow(mouse, layout);
        (desktop.frames(layout), desktop.held())
    }

    fn draw_page(
        &self,
        canvas: &mut Canvas,
        host: &dyn ClientHost,
        frame: &Frame,
        parts: &Parts,
        pointed: Option<Action>,
    ) {
        match frame.entry {
            Entry::Inventory => {
                let (slot, part) = match pointed {
                    Some(Action::Slot(slot)) => (Some(slot), None),
                    Some(Action::Menu(part)) => (None, Some(part)),
                    _ => (None, None),
                };
                let menu = *self.menu.lock().unwrap();
                let selected = menu.map(|menu| menu.slot);
                let dragged = *self.dragged.lock().unwrap();
                self.with_bag(|bag| inventory_page::draw(canvas, host, bag, slot, selected, dragged));
                self.draw_tools(canvas, host, frame.size, pointed);
                if let Some(menu) = menu {
                    let amount = self.typed(host, |screen| screen.amount);
                    item_menu::draw(canvas, menu, parts, &amount, part);
                }
            }
            Entry::Skills => {
                let hovered = match pointed {
                    Some(Action::Learn(skill)) => Some(skill),
                    _ => None,
                };
                skill_page::draw(canvas, frame.size, self.known(), hovered);
            }
            Entry::Settings => {
                let pointed = |action| pointed == Some(action);
                let (smaller, larger) = (pointed(Action::Shrink), pointed(Action::Grow));
                menu::draw_settings(canvas, frame.size, &self.settings, smaller, larger);
            }
            Entry::Exit => {}
        }
    }

    fn draw_tools(
        &self,
        canvas: &mut Canvas,
        host: &dyn ClientHost,
        size: [f32; 2],
        pointed: Option<Action>,
    ) {
        let sorting = *self.sorting.lock().unwrap();
        let hovered = SORTS.into_iter().find(|by| pointed == Some(Action::Sort(*by)));
        tool_row::draw_sorts(canvas, size, sorting, hovered);
        let on_search = pointed == Some(Action::Search);
        tool_row::draw_search(canvas, size, &self.typed(host, |screen| screen.search), on_search);
    }

    fn menu_parts(&self, host: &dyn ClientHost, frames: &[Frame]) -> Parts {
        let menu = *self.menu.lock().unwrap();
        let shown = frames.iter().any(|frame| frame.entry == Entry::Inventory);
        let parts = match menu.filter(|_| shown) {
            Some(menu) => self.with_bag(|bag| item_menu::parts(host, bag, menu)),
            None => Vec::new(),
        };
        if parts.is_empty() {
            self.close_menu();
        }
        parts
    }

    // --------- clickable areas ---------

    fn areas(
        &self,
        canvas: &Canvas,
        layout: Layout,
        frames: &[Frame],
        menu: &Parts,
    ) -> Vec<Area> {
        let mut areas = Vec::new();
        for (entry, at) in layout::rail() {
            let mut rect = around(at, RADIUS);
            if frames.is_empty() {
                let text_width = canvas.text_width(entry.name()) / layout.scale;
                rect[2] = RADIUS + menu::label_rect(at, text_width)[2];
            }
            let rect = on_screen(layout.rail(), layout.scale, rect);
            areas.push(Area { window: None, action: Action::Choose(entry), rect });
        }
        for frame in frames {
            let in_window = self.window_areas(frame, menu).into_iter();
            areas.extend(in_window.map(|(action, rect)| Area {
                window: Some(frame.entry),
                action,
                rect: frame.on_screen(rect),
            }));
        }
        areas
    }

    fn window_areas(
        &self,
        frame: &Frame,
        menu: &Parts,
    ) -> Vec<(Action, [f32; 4])> {
        let mut areas = vec![(Action::Close(frame.entry), around(layout::close(frame.size), RADIUS))];
        areas.extend(self.page_areas(frame));
        if frame.entry == Entry::Inventory {
            areas.retain(|(_, rect)| !menu.iter().any(|(_, part)| shared(*part, *rect).is_some()));
            areas.extend(menu.iter().map(|(part, rect)| (Action::Menu(*part), *rect)));
        }
        areas
    }

    fn page_areas(&self, frame: &Frame) -> Vec<(Action, [f32; 4])> {
        let size = frame.size;
        match frame.entry {
            Entry::Inventory => self
                .with_bag(inventory_page::slots)
                .into_iter()
                .map(|(slot, rect)| (Action::Slot(slot), rect))
                .chain(tool_row::sort_rects(size).map(|(by, rect)| (Action::Sort(by), rect)))
                .chain([(Action::Search, tool_row::search_rect(size))])
                .collect(),
            Entry::Skills => (0..SHOWN)
                .map(|skill| (Action::Learn(skill), around(skill_page::place(skill, size), RADIUS)))
                .collect(),
            Entry::Settings => [
                (Action::Shrink, layout::smaller(size), self.settings.can_shrink()),
                (Action::Grow, layout::larger(size), self.settings.can_grow()),
            ]
            .into_iter()
            .filter(|(_, _, active)| *active)
            .map(|(action, at, _)| (action, around(at, SMALL_RADIUS)))
            .collect(),
            Entry::Exit => Vec::new(),
        }
    }

    fn place_buttons(&self, window: Option<Entry>) {
        let areas = self.areas.lock().unwrap();
        let mut screen = self.screen.lock().unwrap();
        let Screen { widgets, buttons, search, amount } = screen.get_or_insert_with(new_screen);
        let place = |action: Action| {
            let reached = |area: &&Area| area.window == window && area.action == action;
            areas.iter().find(reached).map_or([0.0; 4], |area| area.rect)
        };
        for (id, action) in buttons.iter() {
            if let Some(button) = widgets.button_mut(*id) {
                button.rect = place(*action);
            }
        }
        if let Some(field) = widgets.text_field_mut(*search) {
            field.rect = place(Action::Search);
        }
        if let Some(field) = widgets.text_field_mut(*amount) {
            field.rect = place(Action::Menu(Part::Field));
        }
    }
}

fn draw_covers(canvas: &mut Canvas, frame: &Frame, below: &[Frame]) {
    canvas.move_to([0.0; 2], 1.0);
    for part in below.iter().filter_map(|other| shared(frame.rect(), other.rect())) {
        menu::draw_cover(canvas, part);
    }
}

pub fn is_open(host: &dyn ClientHost) -> bool {
    host.mod_screen() == Some(ID)
}

fn pointed(areas: &[Area], window: Option<Entry>, mouse: [f32; 2]) -> Option<Action> {
    let reached = |area: &&Area| area.window == window && contains(area.rect, mouse);
    areas.iter().find(reached).map(|area| area.action)
}

fn all_actions() -> Vec<Action> {
    let mut actions = vec![Action::Shrink, Action::Grow];
    actions.extend(ENTRIES.map(Action::Choose));
    actions.extend(ENTRIES.map(Action::Close));
    actions.extend(item_menu::all_buttons().into_iter().map(Action::Menu));
    actions.extend(SORTS.map(Action::Sort));
    actions.extend((0..SHOWN).map(Action::Learn));
    actions
}

fn new_screen() -> Screen {
    let mut widgets = Widgets::new();
    let mut add = |action| (widgets.add_button(Button::new([0.0; 4], Text::literal(label(action)))), action);
    let buttons = all_actions().into_iter().map(&mut add).collect();
    let search = widgets.add_text_field(TextField::new([0.0; 4], SEARCH_LENGTH));
    let amount = widgets.add_text_field(TextField::new([0.0; 4], AMOUNT_LENGTH));
    Screen { widgets, buttons, search, amount }
}

fn label(action: Action) -> &'static str {
    match action {
        Action::Choose(entry) => entry.name(),
        Action::Close(_) => "Close",
        Action::Shrink => "-",
        Action::Grow => "+",
        Action::Slot(_) => "Slot",
        Action::Menu(Part::Pick(choice)) => choice.name(),
        Action::Menu(_) => "Amount",
        Action::Search => "Search",
        Action::Sort(by) => by.name(),
        Action::Learn(skill) => SKILLS[skill].name,
    }
}
