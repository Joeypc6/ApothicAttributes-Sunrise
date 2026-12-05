//! Item attribute modifiers: Java's `AttributeEvents.bonusModifiers`, `stackAttrModifierCompat` +
//! `bonusStackModifiers`, and `affixModifiers` (fake base reach and the elytra flight modifier), in
//! that order, as one `ItemAttributeModifierEvent` listener.

use mod_api::*;

pub(crate) const ELYTRA_FLIGHT: &str = "apothic_attributes:elytra_flight";
const ATTACK_DAMAGE: &str = "minecraft:attack_damage";
const ENTITY_INTERACTION_RANGE: &str = "minecraft:entity_interaction_range";
/// `Item.BASE_ATTACK_DAMAGE_ID`.
const BASE_ATTACK_DAMAGE_ID: &str = "minecraft:base_attack_damage";
/// NeoForge `AttributeUtil.BASE_ENTITY_REACH_ID`.
const BASE_ENTITY_REACH_ID: &str = "minecraft:base_entity_reach";

/// `ALObjects.Components.BONUS_ATTRIBUTE_MODIFIERS`: vanilla's `ItemAttributeModifiers.CODEC`.
pub(crate) struct BonusAttributeModifiers;
impl Component for BonusAttributeModifiers {
    type Value = Vec<ItemAttributeModifier>;
    fn id(&self) -> &str {
        "apothic_attributes:bonus_attribute_modifiers"
    }
    fn decode(&self, value: &Tag) -> Option<Self::Value> {
        decode_entries(value, vanilla_group)
    }
    fn encode(&self, value: Self::Value) -> Tag {
        // `EquipmentSlotGroup.CODEC` is `optionalFieldOf("slot", ANY)`: `any` is left out.
        Tag::List(
            value
                .iter()
                .map(|e| encode_entry(e, (e.slot != EquipmentSlotGroup::Any).then(|| vanilla_group_name(e.slot).to_owned())))
                .collect(),
        )
    }
}

/// `StackAttributeModifiers`: its entries and `show_in_tooltip`.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct StackModifiers {
    pub(crate) entries: Vec<ItemAttributeModifier>,
    pub(crate) show_in_tooltip: bool,
}

impl StackModifiers {
    /// `withModifierAdded`: drops the entry with the same attribute and id, then appends.
    pub(crate) fn with_added(mut self, entry: ItemAttributeModifier) -> Self {
        self.entries.retain(|e| !(e.attribute == entry.attribute && e.modifier.id == entry.modifier.id));
        self.entries.push(entry);
        self
    }
}

/// `ALObjects.Components.BONUS_STACK_ATTRIBUTE_MODIFIERS`: `StackAttributeModifiers.CODEC`, either
/// `{modifiers: [...], show_in_tooltip}` or the bare list; each entry's `slot` is an
/// `apothic_attributes:entity_slot_group` id and defaults to `apothic_attributes:any`.
pub(crate) struct BonusStackAttributeModifiers;
impl Component for BonusStackAttributeModifiers {
    type Value = StackModifiers;
    fn id(&self) -> &str {
        "apothic_attributes:bonus_stack_attribute_modifiers"
    }
    fn decode(&self, value: &Tag) -> Option<Self::Value> {
        if let Tag::Compound(_) = value {
            let show_in_tooltip = match value.get("show_in_tooltip") {
                None => true,
                Some(Tag::Byte(b)) => *b != 0,
                Some(_) => return None,
            };
            let entries = decode_entries(value.get("modifiers")?, entity_slot_group)?;
            return Some(StackModifiers { entries, show_in_tooltip });
        }
        Some(StackModifiers { entries: decode_entries(value, entity_slot_group)?, show_in_tooltip: true })
    }
    /// The full form, as `withAlternative` encodes with its first codec; defaults (`show_in_tooltip`
    /// true, slot `any`) are left out as `optionalFieldOf` does.
    fn encode(&self, value: Self::Value) -> Tag {
        let list = value
            .entries
            .iter()
            .map(|e| match e.slot {
                EquipmentSlotGroup::Any => encode_entry(e, None),
                slot => encode_entry(e, Some(format!("apothic_attributes:{}", vanilla_group_name(slot)))),
            })
            .collect();
        let mut fields = vec![("modifiers", Tag::List(list))];
        if !value.show_in_tooltip {
            fields.push(("show_in_tooltip", Tag::Byte(0)));
        }
        Tag::compound(fields)
    }
}

fn decode_entries(value: &Tag, slot: fn(Option<&str>) -> Option<EquipmentSlotGroup>) -> Option<Vec<ItemAttributeModifier>> {
    let Tag::List(list) = value else { return None };
    list.iter().map(|tag| decode_entry(tag, slot)).collect()
}

fn text(tag: Option<&Tag>) -> Option<String> {
    match tag? {
        Tag::String(s) => s.to_string().ok(),
        _ => None,
    }
}

/// `type`, `AttributeModifier.MAP_CODEC` (`id`, `amount`, `operation`) and `slot`.
fn decode_entry(tag: &Tag, slot: fn(Option<&str>) -> Option<EquipmentSlotGroup>) -> Option<ItemAttributeModifier> {
    let attribute = Identifier::parse(&text(tag.get("type"))?).ok()?;
    let id = Identifier::parse(&text(tag.get("id"))?).ok()?;
    let amount = crate::att::number(tag.get("amount"))?;
    let operation = match text(tag.get("operation"))?.as_str() {
        "add_value" => AttributeOperation::AddValue,
        "add_multiplied_base" => AttributeOperation::AddMultipliedBase,
        "add_multiplied_total" => AttributeOperation::AddMultipliedTotal,
        _ => return None,
    };
    let slot = slot(text(tag.get("slot")).as_deref())?;
    Some(ItemAttributeModifier::new(attribute, AttributeModifier::new(id, amount, operation), slot))
}

fn encode_entry(entry: &ItemAttributeModifier, slot: Option<String>) -> Tag {
    let operation = match entry.modifier.operation {
        AttributeOperation::AddValue => "add_value",
        AttributeOperation::AddMultipliedBase => "add_multiplied_base",
        _ => "add_multiplied_total",
    };
    let mut fields = vec![
        ("type", Tag::String(entry.attribute.as_str().into())),
        ("id", Tag::String(entry.modifier.id.as_str().into())),
        ("amount", Tag::Double(entry.modifier.amount.to_bits())),
        ("operation", Tag::String(operation.into())),
    ];
    if let Some(slot) = slot {
        fields.push(("slot", Tag::String(slot.as_str().into())));
    }
    Tag::compound(fields)
}

const GROUPS: [(&str, EquipmentSlotGroup); 11] = [
    ("any", EquipmentSlotGroup::Any),
    ("mainhand", EquipmentSlotGroup::MainHand),
    ("offhand", EquipmentSlotGroup::OffHand),
    ("hand", EquipmentSlotGroup::Hand),
    ("feet", EquipmentSlotGroup::Feet),
    ("legs", EquipmentSlotGroup::Legs),
    ("chest", EquipmentSlotGroup::Chest),
    ("head", EquipmentSlotGroup::Head),
    ("armor", EquipmentSlotGroup::Armor),
    ("body", EquipmentSlotGroup::Body),
    ("saddle", EquipmentSlotGroup::Saddle),
];

/// `EquipmentSlotGroup.CODEC` (by serialized name; `any` when absent).
fn vanilla_group(name: Option<&str>) -> Option<EquipmentSlotGroup> {
    let name = name.unwrap_or("any");
    GROUPS.iter().find(|(n, _)| *n == name).map(|(_, g)| *g)
}

fn vanilla_group_name(group: EquipmentSlotGroup) -> &'static str {
    GROUPS.iter().find(|(_, g)| *g == group).map_or("any", |(n, _)| n)
}

/// `EntitySlotGroup.CODEC` (`ENTITY_SLOT_GROUP.byNameCodec()`: an unprefixed name is a `minecraft:`
/// id, which isn't registered), mapped to vanilla by `EquipmentSlotCompat.toVanilla`: `any` and
/// `any_vanilla` are vanilla `any`, the rest map by name. Every registered group has a vanilla twin,
/// so none is dropped.
pub(crate) fn entity_slot_group(name: Option<&str>) -> Option<EquipmentSlotGroup> {
    let Some(name) = name else { return Some(EquipmentSlotGroup::Any) };
    let id = Identifier::parse(name).ok()?;
    if id.namespace() != "apothic_attributes" {
        return None;
    }
    match id.path() {
        "any" | "any_vanilla" => Some(EquipmentSlotGroup::Any),
        path => vanilla_group(Some(path)).filter(|g| *g != EquipmentSlotGroup::Any),
    }
}

/// `minecraft:elytra`, the only vanilla item whose default components include `minecraft:glider`.
/// A stack view reads only its own component patch and a hook without a host can't name a key, so
/// the key is requested at registration. Another mod's item with a default glider isn't seen
/// (PARITY.md).
pub(crate) static ELYTRA: std::sync::OnceLock<ItemKey> = std::sync::OnceLock::new();

struct Glider;
impl Component for Glider {
    type Value = ();
    fn id(&self) -> &str {
        "minecraft:glider"
    }
    fn decode(&self, _: &Tag) -> Option<()> {
        Some(())
    }
    fn encode(&self, _: ()) -> Tag {
        Tag::compound(std::iter::empty::<(&str, Tag)>())
    }
}

fn has_glider(stack: &ItemStackView<'_>) -> bool {
    if stack.get(&Glider).is_some() {
        return true;
    }
    // A patch that removes the default (`!minecraft:glider`) takes it away again.
    ELYTRA.get() == Some(&stack.item())
        && !stack
            .project()
            .and_then(|s| s.components().map(|c| c.as_nbt().get(&"!minecraft:glider".into()).is_some()))
            .unwrap_or(false)
}

fn id(text: &str) -> Identifier {
    Identifier::parse(text).expect("a valid built-in id")
}

/// The whole listener, in Java's priority order.
pub(crate) fn apply(stack: &ItemStackView<'_>, modifiers: &mut ItemAttributeModifiers) {
    // HIGH bonusModifiers.
    if let Some(bonus) = stack.get(&BonusAttributeModifiers) {
        for e in bonus {
            modifiers.add(e.attribute, e.modifier, e.slot);
        }
    }
    // HIGH stackAttrModifierCompat + bonusStackModifiers: rebuilding from the converted list adds the
    // bonus entries after the existing ones, keeping the first of each (attribute, id).
    if let Some(bonus) = stack.get(&BonusStackAttributeModifiers) {
        for e in bonus.entries {
            modifiers.add(e.attribute, e.modifier, e.slot);
        }
    }
    // LOW affixModifiers.
    affix_modifiers(modifiers, has_glider(stack));
}

pub(crate) fn affix_modifiers(modifiers: &mut ItemAttributeModifiers, glider: bool) {
    let attack_damage = id(ATTACK_DAMAGE);
    let reach = id(ENTITY_INTERACTION_RANGE);
    let base_ad = id(BASE_ATTACK_DAMAGE_ID);
    let base_reach = id(BASE_ENTITY_REACH_ID);
    if modifiers.iter().any(|e| e.attribute == attack_damage && e.modifier.id == base_ad) {
        let has_base_ar = modifiers.iter().any(|e| e.attribute == reach && e.modifier.id == base_reach);
        let has_other_ar = modifiers.iter().any(|e| e.attribute == reach && e.modifier.id != base_reach);
        if !has_base_ar && has_other_ar {
            modifiers.add(reach, AttributeModifier::new(base_reach, 0.0, AttributeOperation::AddValue), EquipmentSlotGroup::MainHand);
        }
    }
    let flight = id(ELYTRA_FLIGHT);
    if glider && !modifiers.iter().any(|e| e.attribute == flight) {
        modifiers.add(
            flight,
            AttributeModifier::new(id("apothic_attributes:elytra_item_flight"), 1.0, AttributeOperation::AddValue),
            EquipmentSlotGroup::Chest,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(slot: Option<&str>) -> Tag {
        let mut fields = vec![
            ("type", Tag::String("minecraft:armor".into())),
            ("id", Tag::String("test:bonus".into())),
            ("amount", Tag::Double(2.5f64.to_bits())),
            ("operation", Tag::String("add_multiplied_base".into())),
        ];
        if let Some(slot) = slot {
            fields.push(("slot", Tag::String(slot.into())));
        }
        Tag::compound(fields)
    }

    #[test]
    fn vanilla_codec_reads_a_list_with_the_vanilla_slot_names() {
        let read = BonusAttributeModifiers.decode(&Tag::List(vec![entry(Some("chest")), entry(None)])).unwrap();
        assert_eq!(read[0].slot, EquipmentSlotGroup::Chest);
        assert_eq!(read[1].slot, EquipmentSlotGroup::Any);
        assert_eq!(read[0].modifier.amount, 2.5);
        assert_eq!(read[0].modifier.operation, AttributeOperation::AddMultipliedBase);
        // One bad entry fails the whole list, as the codec does.
        assert!(BonusAttributeModifiers.decode(&Tag::List(vec![entry(Some("pocket"))])).is_none());
    }

    #[test]
    fn stack_codec_reads_both_forms_and_entity_slot_group_ids() {
        let list = Tag::List(vec![entry(Some("apothic_attributes:mainhand")), entry(None), entry(Some("apothic_attributes:any_vanilla"))]);
        let bare = BonusStackAttributeModifiers.decode(&list).unwrap();
        let full = BonusStackAttributeModifiers.decode(&Tag::compound([("modifiers", list), ("show_in_tooltip", Tag::Byte(0))])).unwrap();
        assert_eq!(bare.entries, full.entries);
        assert!(bare.show_in_tooltip && !full.show_in_tooltip);
        assert_eq!(bare.entries.iter().map(|e| e.slot).collect::<Vec<_>>(), [EquipmentSlotGroup::MainHand, EquipmentSlotGroup::Any, EquipmentSlotGroup::Any]);
        // An unprefixed name is a minecraft: id, which the slot group registry doesn't have.
        assert!(BonusStackAttributeModifiers.decode(&Tag::List(vec![entry(Some("mainhand"))])).is_none());
        let round = BonusStackAttributeModifiers.decode(&BonusStackAttributeModifiers.encode(full.clone())).unwrap();
        assert_eq!(round, full);
        let added = full.with_added(bare.entries[0].clone());
        assert_eq!(added.entries.len(), 1, "every entry with the same attribute and id goes, the new one is appended");
    }

    fn reach(modifiers: &ItemAttributeModifiers) -> Vec<String> {
        modifiers.iter().filter(|e| e.attribute.as_str() == ENTITY_INTERACTION_RANGE).map(|e| e.modifier.id.as_str().to_owned()).collect()
    }

    #[test]
    fn a_weapon_with_other_reach_gets_the_zero_base_reach() {
        let mut m = ItemAttributeModifiers::default();
        m.add(id(ATTACK_DAMAGE), AttributeModifier::new(id(BASE_ATTACK_DAMAGE_ID), 5.0, AttributeOperation::AddValue), EquipmentSlotGroup::MainHand);
        affix_modifiers(&mut m, false);
        assert!(reach(&m).is_empty(), "no other reach modifier: nothing added");
        m.add(id(ENTITY_INTERACTION_RANGE), AttributeModifier::new(id("test:reach"), 1.0, AttributeOperation::AddValue), EquipmentSlotGroup::MainHand);
        affix_modifiers(&mut m, false);
        assert_eq!(reach(&m), ["test:reach", BASE_ENTITY_REACH_ID]);
        let base = m.iter().find(|e| e.modifier.id.as_str() == BASE_ENTITY_REACH_ID).unwrap();
        assert_eq!((base.modifier.amount, base.slot), (0.0, EquipmentSlotGroup::MainHand));
    }

    #[test]
    fn a_glider_gets_one_elytra_flight_on_the_chest_unless_it_has_one() {
        let mut m = ItemAttributeModifiers::default();
        affix_modifiers(&mut m, true);
        let flight: Vec<_> = m.iter().filter(|e| e.attribute.as_str() == ELYTRA_FLIGHT).collect();
        assert_eq!(flight.len(), 1);
        assert_eq!((flight[0].modifier.amount, flight[0].slot), (1.0, EquipmentSlotGroup::Chest));
        assert_eq!(flight[0].modifier.id.as_str(), "apothic_attributes:elytra_item_flight");
        let mut own = ItemAttributeModifiers::default();
        own.add(id(ELYTRA_FLIGHT), AttributeModifier::new(id("test:wings"), 0.0, AttributeOperation::AddValue), EquipmentSlotGroup::Body);
        affix_modifiers(&mut own, true);
        assert_eq!(own.len(), 1);
        let mut none = ItemAttributeModifiers::default();
        affix_modifiers(&mut none, false);
        assert!(none.is_empty());
    }
}
