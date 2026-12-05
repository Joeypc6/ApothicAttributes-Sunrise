mod att;
mod block_xp;
mod catalog;
mod client;
mod commands;
mod config;
/// The `AbilityCooldowns` API for dependent ports.
pub mod cooldowns;
mod combat_rules;
mod draw_speed;
mod effects;
mod mechanics;
mod modifiers;
mod rng;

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
        mechanics::register(registrar);
        combat_rules::register(registrar);
        effects::register(registrar);
        cooldowns::COOLDOWNS.register(registrar);
        let _ = modifiers::ELYTRA.set(registrar.item_key("minecraft:elytra"));
    }

    /// `ALConfig.load()`: the server's copy of the config.
    fn server_about_to_start(&self, host: &mut dyn ServerHost, _event: &mut ServerAboutToStartEvent) {
        config::load(host.config_dir());
    }

    /// Java's `al_config` reload listener.
    fn add_server_reload_listeners(&self, _context: &dyn ReloadContext, _event: &mut AddServerReloadListenersEvent<'_>) {
        config::reload();
    }

    /// `ApothicAttributes.pruneCooldowns`.
    fn player_logged_in(&self, host: &mut dyn ServerHost, event: &mut PlayerLoggedInEvent<'_>) {
        cooldowns::prune_on_login(host, event.player);
    }

    /// `AttributesLibClient.potionTooltips`.
    fn item_tooltip(&self, host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
        client::item_tooltip(host, event);
    }

    /// `AttributesLibClient.effectGuiTooltips` (HIGH).
    #[listener(priority = 100)]
    fn gather_effect_screen_tooltips(&self, host: &dyn ClientHost, event: &mut GatherEffectScreenTooltipsEvent<'_, '_>) {
        client::effect_tooltips(host, event);
    }

    /// Java's `/apoth` root with `BonusModifierCommand` under it.
    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        event.commands.push(commands::command());
    }

    /// Java's `bonusModifiers`, `stackAttrModifierCompat` and `affixModifiers`, in Java's order.
    fn item_attribute_modifier(&self, event: &mut ItemAttributeModifierEvent<'_>) {
        modifiers::apply(&event.stack, event.modifiers);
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

    /// Java's `AttributeEvents.blockBreak` (HIGH): read the breaker's multiplier here...
    fn break_block(&self, host: &mut dyn ServerHost, event: &mut BreakBlockEvent<'_>) -> Flow {
        block_xp::break_block(host, event)
    }

    /// ...and scale the dropped experience here.
    #[listener(priority = 100)]
    fn block_drops(&self, _level: &dyn LevelHost, event: &mut BlockDropsEvent<'_>) -> Flow {
        block_xp::block_drops(event)
    }

    /// Java's `AttributeEvents.heal` (HIGH): scale healing by `healing_received`.
    #[listener(priority = 100)]
    fn living_heal(&self, _context: &dyn LoopContext, event: &mut LivingHealEvent<'_>) -> Flow {
        mechanics::heal(event)
    }

    /// Java's `AttributeEvents.arrow` (default): scale a joining arrow once.
    fn entity_join_level(
        &self,
        host: &mut dyn ServerHost,
        event: &mut EntityJoinLevelEvent<'_>,
    ) -> Flow {
        mechanics::arrow(host, event)
    }

    /// Java's three `LivingIncomingDamageEvent` listeners in one call, in Java's order
    /// (projDmg HIGHEST, then crit and melee dodge HIGH); 300 matches projDmg's priority.
    #[listener(priority = 300)]
    fn living_incoming_damage(
        &self,
        level: &mut dyn HitHost,
        event: &mut LivingIncomingDamageEvent<'_>,
    ) -> Flow {
        mechanics::incoming_damage(level, event)
    }

    /// Java's `AttributeEvents.dodge` (projectile branch, HIGH). `fixMCF9370` (LOWEST,
    /// receiveCancelled) has no public write surface, so its situation is only detected
    /// and logged here.
    #[listener(priority = 100)]
    fn projectile_impact(
        &self,
        host: &mut dyn ServerHost,
        event: &mut ProjectileImpactEvent<'_>,
    ) -> Flow {
        mechanics::projectile_impact(host, event)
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
