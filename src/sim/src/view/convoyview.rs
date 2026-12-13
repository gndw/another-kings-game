//! The carts on the road between towns, for the land panel and the towns' pages (`get_convoys`).

use bevy_ecs::prelude::*;
use serde::Serialize;

use super::ResourceRefView;
use crate::components::*;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConvoyView {
    pub id: u32,
    pub carts: u32,
    /// The settlement the carts are from, and the one they are sent to.
    pub home: ConvoyStopView,
    pub to: ConvoyStopView,
    /// What they carry or were sent to fetch.
    pub resource: ResourceRefView,
    /// How much of it; 0 on the way home after a delivery.
    pub amount: u32,
    /// Whether they come home with the goods, rather than take them away.
    pub is_fetching: bool,
    /// Whether the goods are to be sold overseas.
    pub is_export: bool,
    /// Days until the goods arrive (0: they wait to be unloaded), and until the carts are home.
    pub arrives_in: u32,
    pub home_in: u32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConvoyStopView {
    pub id: String,
    pub name: String,
}

impl ConvoyView {
    /// Every convoy, in the order they were sent.
    pub fn all(world: &mut World) -> Vec<Self> {
        let mut convoys = world.query::<(&ConvoyId, &ConvoyCarts, &ConvoyErrand, &ConvoyRoute, &ConvoyDay, &ConvoyCargo)>();
        let world = &*world;
        let mut views: Vec<Self> = convoys.iter(world).filter_map(|c| Self::of(world, c)).collect();
        views.sort_by_key(|v| v.id);
        views
    }

    fn of(
        world: &World,
        (id, carts, errand, route, day, cargo): (&ConvoyId, &ConvoyCarts, &ConvoyErrand, &ConvoyRoute, &ConvoyDay, &ConvoyCargo),
    ) -> Option<Self> {
        let stop = |settlement: Entity| {
            Some(ConvoyStopView { id: world.get::<SettlementId>(settlement)?.0.clone(), name: world.get::<SettlementName>(settlement)?.0.clone() })
        };

        Some(ConvoyView {
            id: id.0,
            carts: carts.0,
            home: stop(route.home)?,
            to: stop(route.to)?,
            resource: ResourceRefView::of(world, cargo.resource)?,
            amount: cargo.amount,
            is_fetching: *errand == ConvoyErrand::Fetch,
            is_export: *errand == ConvoyErrand::Export,
            arrives_in: errand.unloads_on(route).saturating_sub(day.0),
            home_in: (route.days * 2).saturating_sub(day.0),
        })
    }
}
