use libwebrtc::peer_connection_factory::{PeerConnectionFactory, RtcConfiguration};

fn main() {
    let peer_connection_factory = PeerConnectionFactory::default();
    let _peer_connection = peer_connection_factory
        .create_peer_connection(RtcConfiguration::default())
        .unwrap();
}
