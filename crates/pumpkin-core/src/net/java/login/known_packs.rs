#[allow(clippy::wildcard_imports)]
use super::*;

impl PendingConnection {
    /// Registries and tags are sent in the 26.3 format; for older clients the multiversion
    /// plugin rewrites them in `JavaConnectionPacketSentEvent`.
    pub async fn handle_known_packs(&mut self, server: &Server) {
        let version = CURRENT_MC_VERSION;
        for reg in server
            .datapack_manager
            .dynamic_registry_manager
            .synced_snapshot()
        {
            let custom;
            let entries = if reg.registry_id == "minecraft:test_instance" {
                custom = server.datapack_manager.get_test_instance_registry_entries();
                &custom
            } else {
                &reg.entries
            };
            self.send_packet_now(&CRegistryData::new(&reg.registry_id, entries))
                .await;
        }
        let mut tags = Vec::new();
        for &key in pumpkin_data::tag::RegistryKey::NETWORK_KEYS {
            if pumpkin_data::tag::get_registry_key_tags(version, key)
                .is_some_and(|map| !map.is_empty())
            {
                tags.push(key);
            }
        }
        self.send_packet_now(&CUpdateTags::new(&tags)).await;
        self.send_packet_now(&CFinishConfig).await;
    }
}
