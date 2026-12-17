use pumpkin_data::item::Item;

#[test]
fn s31_sorted_item_lookup_round_trips_every_generated_id() {
    let mut count = 0;
    for id in 0..=u16::MAX {
        let Some(item) = Item::from_id(id) else {
            continue;
        };
        let key = item.registry_key;
        assert_eq!(Item::from_registry_key(key).map(|v| v.id), Some(id));
        let qualified = format!("minecraft:{key}");
        assert_eq!(Item::from_registry_key(&qualified).map(|v| v.id), Some(id));
        count += 1;
    }
    assert_eq!(count, 1686);
    for bad in [
        "",
        "minecraft:",
        "other:stone",
        "minecraft:minecraft:stone",
        "Stone",
    ] {
        assert!(Item::from_registry_key(bad).is_none());
    }
}
