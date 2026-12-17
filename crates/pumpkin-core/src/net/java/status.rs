use pumpkin_protocol::{
    Players,
    java::client::status::{CPingResponse, CStatusResponse},
    java::server::status::SStatusPingRequest,
};

use std::sync::Arc;

use crate::{net::java::pending::PendingConnection, server::Server};
use tracing::debug;

impl PendingConnection {
    pub async fn handle_status_request(&mut self, server: &Arc<Server>) {
        debug!("Handling status request");
        let client_version = self.version.load();
        let mut status_response = {
            let status = server.get_status();
            status
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .get_status_response(client_version.protocol_version())
        };
        status_response.players.get_or_insert_with(|| Players {
            max: 0,
            online: 0,
            sample: vec![],
        });

        let status_json = serde_json::to_string(&status_response).unwrap_or_default();
        self.send_packet_now(&CStatusResponse::new(status_json))
            .await;
    }

    pub async fn handle_ping_request(&mut self, ping_request: SStatusPingRequest) {
        debug!("Handling ping request");
        self.send_packet_now(&CPingResponse::new(ping_request.payload))
            .await;
        self.close();
    }
}
