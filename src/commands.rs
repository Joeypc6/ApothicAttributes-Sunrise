//! `/apoth add_bonus_modifier` (Java's `BonusModifierCommand`, under the `/apoth` root that
//! `AttributeEvents.cmds` builds): adds a bonus stack attribute modifier to the held item.

use std::sync::atomic::{AtomicU64, Ordering};

use mod_api::*;

use crate::modifiers::{BonusStackAttributeModifiers, StackModifiers, entity_slot_group};

/// Brigadier's message for an exception a command throws (`command.failed`): Java's
/// `orElseThrow`, `Operation.valueOf` and `checkNotNull` failures all end here.
fn failed() -> Box<Text> {
    Box::new(Text::translate("command.failed", Vec::new()))
}

/// `Operation.valueOf(op.toUpperCase(Locale.ROOT))`.
pub(crate) fn operation(op: &str) -> Option<AttributeOperation> {
    match op.to_uppercase().as_str() {
        "ADD_VALUE" => Some(AttributeOperation::AddValue),
        "ADD_MULTIPLIED_BASE" => Some(AttributeOperation::AddMultipliedBase),
        "ADD_MULTIPLIED_TOTAL" => Some(AttributeOperation::AddMultipliedTotal),
        _ => None,
    }
}

/// A random `int` for the modifier's id (`p.level().getRandom().nextInt()`). The level's random
/// stream isn't reachable from a command, so this draws from its own stream; only the id's
/// suffix depends on it.
fn next_int() -> i32 {
    static STATE: AtomicU64 = AtomicU64::new(0);
    let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos() as u64);
    let mut x = STATE.fetch_add(0x9E37_79B9_7F4A_7C15, Ordering::Relaxed) ^ seed;
    x ^= x >> 33;
    x = x.wrapping_mul(0xff51_afd7_ed55_8ccd);
    x ^= x >> 33;
    x as i32
}

pub(crate) fn command() -> CommandRegistration {
    Command::op("apoth add_bonus_modifier <attribute:id> <op:word> <value:number> <slot:id>", 2).executes(|host, _source, invocation| {
        let Some(player) = invocation.player() else {
            return Err(Box::new(Text::translate("permissions.requires.player", Vec::new())));
        };
        let text = |name: &str| match invocation.argument(name) {
            Some(CommandArgumentValue::String(s)) => Some(s.clone()),
            _ => None,
        };
        let attribute = text("attribute").and_then(|a| Identifier::parse(&a).ok()).ok_or_else(failed)?;
        // `BuiltInRegistries.ATTRIBUTE.get(id).orElseThrow()`.
        let registry = Identifier::parse("minecraft:attribute").map_err(|_| failed())?;
        if host.registry_protocol_id(&registry, &attribute).is_none() {
            return Err(failed());
        }
        let op = text("op").as_deref().and_then(operation).ok_or_else(failed)?;
        let slot = entity_slot_group(text("slot").as_deref().or(Some(""))).ok_or_else(failed)?;
        // FloatArgumentType: the value is a float.
        let value = match invocation.argument("value") {
            Some(CommandArgumentValue::Number(v)) => f64::from(*v as f32),
            _ => return Err(failed()),
        };
        let Some(selected) = player.selected_slot(&*host) else { return Err(failed()) };
        let Some(Some(mut stack)) = player.with_inventory(&*host, |inv| inv.get(selected as u32).and_then(|s| s.project())) else {
            // An empty hand: Java sets the component on the empty stack, which nothing keeps.
            return Ok(0);
        };
        let bonus = stack.get(&BonusStackAttributeModifiers).unwrap_or(StackModifiers { entries: Vec::new(), show_in_tooltip: true });
        let id = Identifier::parse(&format!("apothic_attributes:command_generated_{}", next_int())).map_err(|_| failed())?;
        let entry = ItemAttributeModifier::new(attribute, AttributeModifier::new(id, value, op), slot);
        stack.set(&BonusStackAttributeModifiers, bonus.with_added(entry)).map_err(|_| failed())?;
        player.set_inventory_slot(host, selected as u32, Some(stack)).map_err(|_| failed())?;
        Ok(0)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn operation_names_are_java_enum_names_any_case() {
        assert_eq!(operation("add_value"), Some(AttributeOperation::AddValue));
        assert_eq!(operation("ADD_MULTIPLIED_TOTAL"), Some(AttributeOperation::AddMultipliedTotal));
        assert_eq!(operation("Add_Multiplied_Base"), Some(AttributeOperation::AddMultipliedBase));
        assert_eq!(operation("multiply"), None);
    }

    #[test]
    fn slot_argument_needs_the_namespace() {
        assert_eq!(entity_slot_group(Some("apothic_attributes:chest")), Some(EquipmentSlotGroup::Chest));
        assert_eq!(entity_slot_group(Some("chest")), None);
    }
}
