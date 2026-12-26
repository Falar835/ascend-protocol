use crate::ground::hold::Amount;
use crate::ground::placing;
use crate::inventory::inventory;
use crate::skills::skills;
use mod_api::{
    ClientHost, IPayloadContext, PayloadCodec, PayloadId, Registrar, ToServer, VarInt,
};
use std::sync::OnceLock;

const VERSION: &str = "4";
const ORDER: &str = "ascend_protocol:order";

static TO_SERVER: OnceLock<ToServer<Packet>> = OnceLock::new();

#[derive(Clone)]
pub enum Order {
    Move { from: u32, to: u32 },
    Drop { slot: u32 },
    Split { slot: u32, count: u32 },
    Delete { slot: u32, count: u32 },
    Arrange { order: Vec<u32> },
    Learn { skill: usize },
    Place { pos: [i32; 3], spot: u32, amount: Amount },
}

#[derive(PayloadCodec)]
struct Packet {
    kind: VarInt,
    numbers: Vec<VarInt>,
}

// --------- packet ---------

impl From<Order> for Packet {
    fn from(order: Order) -> Self {
        let (kind, numbers) = match order {
            Order::Move { from, to } => (0, vec![from as i32, to as i32]),
            Order::Drop { slot } => (1, vec![slot as i32]),
            Order::Learn { skill } => (2, vec![skill as i32]),
            Order::Place { pos: [x, y, z], spot, amount: Amount::One } => (3, vec![x, y, z, spot as i32]),
            Order::Place { pos: [x, y, z], spot, amount: Amount::All } => (4, vec![x, y, z, spot as i32]),
            Order::Split { slot, count } => (5, vec![slot as i32, count as i32]),
            Order::Delete { slot, count } => (6, vec![slot as i32, count as i32]),
            Order::Arrange { order } => (7, order.into_iter().map(|slot| slot as i32).collect()),
        };
        Self { kind: VarInt(kind), numbers: numbers.into_iter().map(VarInt).collect() }
    }
}

impl Packet {
    fn order(&self) -> Option<Order> {
        let number = |index: usize| self.numbers.get(index).map(|number| number.0);
        let count = |index: usize| u32::try_from(number(index)?).ok();
        let pos = || Some([number(0)?, number(1)?, number(2)?]);
        match self.kind.0 {
            0 => Some(Order::Move { from: count(0)?, to: count(1)? }),
            1 => Some(Order::Drop { slot: count(0)? }),
            2 => Some(Order::Learn { skill: count(0)? as usize }),
            3 => Some(Order::Place { pos: pos()?, spot: count(3)?, amount: Amount::One }),
            4 => Some(Order::Place { pos: pos()?, spot: count(3)?, amount: Amount::All }),
            5 => Some(Order::Split { slot: count(0)?, count: count(1)? }),
            6 => Some(Order::Delete { slot: count(0)?, count: count(1)? }),
            7 => Some(Order::Arrange { order: (0..self.numbers.len()).map(count).collect::<Option<_>>()? }),
            _ => None,
        }
    }
}

// --------- client to server ---------

pub fn register(registrar: &mut dyn Registrar) {
    let mut payloads = registrar.payload_handlers();
    let mut view = payloads.registrar(VERSION);
    let to_server = view.play_to_server_typed::<Packet>(PayloadId(ORDER.into()), receive);
    let _ = TO_SERVER.set(to_server);
}

pub fn send(host: &mut dyn ClientHost, order: Order) {
    if let Some(to_server) = TO_SERVER.get() {
        let _ = to_server.send(host, &order.into());
    }
}

fn receive(packet: Packet, context: &mut dyn IPayloadContext) -> Result<(), String> {
    let (Some(order), Ok(player)) = (packet.order(), context.player()) else {
        return Ok(());
    };
    let Ok(host) = context.server_host() else {
        return Ok(());
    };
    match order {
        Order::Move { from, to } => inventory::move_stack(host, player, from, to),
        Order::Drop { slot } => inventory::drop_stack(host, player, slot),
        Order::Split { slot, count } => inventory::split_stack(host, player, slot, count),
        Order::Delete { slot, count } => inventory::delete_stack(host, player, slot, count),
        Order::Arrange { order } => inventory::arrange(host, player, &order),
        Order::Learn { skill } => {
            if let Some(uuid) = player.entity().uuid(host) {
                skills::learn(host, uuid, skill);
            }
        }
        Order::Place { pos, spot, amount } => {
            placing::place(host, player, pos, spot as usize, amount);
        }
    }
    Ok(())
}
