mod catalog;
mod draw_speed;

use catalog::{ATTRIBUTES, Display};
use mod_api::*;

const EXPERIENCE_GAINED: &str = "apothic_attributes:experience_gained";
const DRAW_SPEED: &str = "apothic_attributes:draw_speed";

#[derive(Default)]
struct Attributes;

#[mod_api::sunrise_mod]
impl Hooks for Attributes {
    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        for definition in ATTRIBUTES {
            let display = match definition.display {
                Display::Ranged => AttributeDisplay::Ranged,
                Display::Percentage => AttributeDisplay::Percentage,
                Display::Boolean => AttributeDisplay::Boolean,
            };
            registrar
                .declare_attribute(
                    definition.id,
                    definition.default,
                    definition.min,
                    definition.max,
                    true,
                    Sentiment::Positive,
                    AttributeTooltip {
                        display,
                        ..Default::default()
                    },
                )
                .expect("the Java attribute catalog must register");
        }
        for entity in include_str!("living_entities.txt").lines() {
            let attributes = ATTRIBUTES
                .iter()
                .map(|definition| (format!("apothic_attributes:{}", definition.id), None))
                .collect();
            registrar
                .modify_entity_attributes(entity, attributes)
                .expect("each pinned vanilla entity has a default attribute row");
        }
    }

    #[listener(priority = 100)]
    fn living_experience_drop(
        &self,
        host: &mut dyn ServerHost,
        event: &mut LivingExperienceDropEvent<'_>,
    ) -> Flow {
        if let Some(factor) = event
            .attacking_player
            .and_then(|uuid| host.player(uuid))
            .and_then(|player| host.living(player.entity()))
            .and_then(|entity| entity.attribute_value(host, EXPERIENCE_GAINED))
        {
            event.amount = (f64::from(event.amount) * factor) as i32;
        }
        Flow::Continue
    }

    fn living_entity_use_item_tick(
        &self,
        host: HostSide<'_>,
        event: &mut LivingEntityUseItemTickEvent<'_>,
    ) -> Flow {
        let host: &dyn Host = match host {
            HostSide::Server(host) => host,
            HostSide::Client(host) => host,
        };
        let Some(entity) = event.entity.and_then(|id| host.entity(id as u32)) else {
            return Flow::Continue;
        };
        if entity
            .kind(host)
            .and_then(|kind| kind.id(host))
            .is_none_or(|id| id != "minecraft:player")
        {
            return Flow::Continue;
        }
        let Some(item) = event.stack.item().id(host) else {
            return Flow::Continue;
        };
        if !matches!(
            item,
            "minecraft:bow" | "minecraft:crossbow" | "minecraft:trident"
        ) {
            return Flow::Continue;
        }
        if let Some((speed, tick)) = host
            .living(entity)
            .and_then(|living| living.attribute_value(host, DRAW_SPEED))
            .zip(entity.tick_count(host))
        {
            event.duration = event
                .duration
                .wrapping_add(draw_speed::duration_offset(speed, tick));
        }
        Flow::Continue
    }
}
