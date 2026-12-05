//! `AttributesLibClient.potionTooltips` and `effectGuiTooltips`: effect descriptions (`<effect
//! description id>.desc`) on single-custom-effect potions and in the inventory's effect tooltips,
//! and the effect tooltip's duration folded into its name line.

use std::sync::OnceLock;

use mod_api::text::TextStyle;
use mod_api::*;

const DARK_GRAY: u32 = 0x55_5555;

/// The client's `Enable Potion Tooltips` (Java reads the file on the client too; client-authoritative).
fn potion_tooltips_enabled(host: &dyn ClientHost) -> bool {
    static ENABLED: OnceLock<bool> = OnceLock::new();
    *ENABLED.get_or_init(|| {
        let text = std::fs::read(host.config_dir().join(crate::config::FILE)).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
        crate::config::parse(&text).enable_potion_tooltips
    })
}

/// `minecraft:potion_contents`' `custom_effects` ids (the bare potion-id form has none).
struct PotionContents;
impl Component for PotionContents {
    type Value = Vec<String>;
    fn id(&self) -> &str {
        "minecraft:potion_contents"
    }
    fn decode(&self, value: &Tag) -> Option<Vec<String>> {
        let Some(Tag::List(list)) = value.get("custom_effects") else { return Some(Vec::new()) };
        list.iter()
            .map(|e| match e.get("id") {
                Some(Tag::String(id)) => id.to_string().ok().map(|id| Identifier::parse(&id).map_or(id, |i| i.as_str().to_owned())),
                _ => None,
            })
            .collect()
    }
    fn encode(&self, _: Vec<String>) -> Tag {
        unreachable!("read only")
    }
}

/// `MobEffect.getDescriptionId()`: `effect.<namespace>.<path>`.
fn description_id(effect: &str) -> String {
    let (ns, path) = effect.split_once(':').unwrap_or(("minecraft", effect));
    format!("effect.{ns}.{}", path.replace('/', "."))
}

/// Whether the effect has attribute modifiers (`attributeModifiers.isEmpty()`): vanilla's and this
/// mod's. Another mod's effect is taken to have none (the SDK can't read an effect's templates).
fn has_modifiers(effect: &str) -> bool {
    matches!(
        effect,
        "minecraft:speed"
            | "minecraft:slowness"
            | "minecraft:haste"
            | "minecraft:mining_fatigue"
            | "minecraft:strength"
            | "minecraft:weakness"
            | "minecraft:health_boost"
            | "minecraft:absorption"
            | "minecraft:luck"
            | "minecraft:unluck"
            | "apothic_attributes:grievous"
            | "apothic_attributes:knowledge"
            | "apothic_attributes:vitality"
            | "apothic_attributes:flying"
    )
}

fn styled(text: Text, color: &str, italic: bool) -> Text {
    let mut style = TextStyle::default();
    style.color = Some(color.to_owned());
    if italic {
        style.italic = Some(true);
    }
    text.with_style(style)
}

/// The description line Java adds: the translation when one exists, else the bare key in italics
/// with advanced tooltips for an effect without modifiers.
fn description(host: &dyn ClientHost, effect: &str, advanced: bool) -> Option<Text> {
    let key = format!("{}.desc", description_id(effect));
    if host.translate(&key).is_some() {
        Some(styled(Text::translate(key, Vec::new()), "dark_gray", false))
    } else if advanced && !has_modifiers(effect) {
        Some(styled(Text::translate(key, Vec::new()), "dark_gray", true))
    } else {
        None
    }
}

pub(crate) fn item_tooltip(host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
    if !potion_tooltips_enabled(host) {
        return;
    }
    // `stack.getItem() instanceof PotionItem`: the potion and its splash and lingering forms.
    let Some(item) = event.stack.item().id(host) else { return };
    if !matches!(item, "minecraft:potion" | "minecraft:splash_potion" | "minecraft:lingering_potion") {
        return;
    }
    let effects = event.stack.get(&PotionContents).unwrap_or_default();
    if effects.len() != 1 || event.lines.len() < 2 {
        return;
    }
    if let Some(line) = description(host, &effects[0], event.advanced) {
        let _ = event.lines.insert(2, line, DARK_GRAY);
    }
}

pub(crate) fn effect_tooltips(host: &dyn ClientHost, event: &mut GatherEffectScreenTooltipsEvent<'_, '_>) {
    let Some(effect) = event.effect.id.id(host).map(str::to_owned) else { return };
    let tooltip = &mut *event.tooltip;
    if tooltip.len() < 2 {
        return;
    }
    let (Some((name, color)), Some((duration, _))) = (tooltip.get(0), tooltip.get(1)) else { return };
    tooltip.remove(1);
    let duration = styled(Text::translate("(%s)", vec![duration]), "white", false);
    let advanced = host.gui_options().advanced_item_tooltips;
    let mut name = name.append(Text::literal(" ")).append(duration);
    if advanced {
        name = name.append(Text::literal(" ")).append(styled(Text::translate("[%s]", vec![Text::literal(effect.clone())]), "gray", false));
    }
    let _ = tooltip.set(0, (name, color));
    if let Some(line) = description(host, &effect, advanced) {
        let _ = tooltip.push((line, DARK_GRAY));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn description_ids_follow_util_make_description_id() {
        assert_eq!(description_id("apothic_attributes:bleeding"), "effect.apothic_attributes.bleeding");
        assert_eq!(description_id("minecraft:speed"), "effect.minecraft.speed");
    }

    #[test]
    fn only_custom_effects_count() {
        let bare = Tag::String("minecraft:swiftness".into());
        assert_eq!(PotionContents.decode(&bare), Some(Vec::new()));
        let one = Tag::compound([(
            "custom_effects",
            Tag::List(vec![Tag::compound([("id", Tag::String("apothic_attributes:sundering".into()))])]),
        )]);
        assert_eq!(PotionContents.decode(&one), Some(vec!["apothic_attributes:sundering".to_owned()]));
    }
}
