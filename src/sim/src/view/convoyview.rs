//! The carts on the road between towns, for the map and the towns' pages (`get_convoys`).

use bevy_ecs::prelude::*;
use serde::Serialize;

use super::ResourceRefView;
use crate::components::*;
use crate::resources::Routes;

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
    /// Whether the goods are on the carts now.
    pub is_loaded: bool,
    /// Whether they come home with the goods, rather than take them away.
    pub is_fetching: bool,
    /// Whether the goods are to be sold overseas.
    pub is_export: bool,
    /// Days until the goods arrive (0: they wait to be unloaded), and until the carts are home.
    pub arrives_in: u32,
    pub home_in: u32,
    /// Where they are now: the id of the road, and how far along it, from 0 at its first end to 1.
    pub road_id: String,
    pub position: f32,
    /// Whether they are heading for its second end.
    pub is_forwards: bool,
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
        let is_fetching = *errand == ConvoyErrand::Fetch;

        // How many days from home it is, going there or coming back, and on which road that is.
        let mut along = if day.0 <= route.days { day.0 } else { (route.days * 2).saturating_sub(day.0) };
        let legs = &world.resource::<Routes>().between(route.home, route.to)?.legs;
        let mut leg = legs.first()?;
        for (i, l) in legs.iter().enumerate() {
            leg = l;
            if along <= l.days || i + 1 == legs.len() {
                break;
            }
            along -= l.days;
        }
        let share = along as f32 / leg.days as f32;

        Some(ConvoyView {
            id: id.0,
            carts: carts.0,
            home: stop(route.home)?,
            to: stop(route.to)?,
            resource: ResourceRefView::of(world, cargo.resource)?,
            amount: cargo.amount,
            is_loaded: cargo.amount > 0 && (!is_fetching || day.0 >= route.days),
            is_fetching,
            is_export: *errand == ConvoyErrand::Export,
            arrives_in: errand.unloads_on(route).saturating_sub(day.0),
            home_in: (route.days * 2).saturating_sub(day.0),
            road_id: world.get::<RoadId>(leg.road)?.0.clone(),
            position: if leg.is_forwards { share } else { 1.0 - share },
            is_forwards: leg.is_forwards == (day.0 < route.days),
        })
    }
}
