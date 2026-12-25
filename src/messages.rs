use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// The kind of device a peer runs on, from a fixed list (never the raw user agent).
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DeviceKind {
    Iphone,
    Ipad,
    Android,
    Mac,
    Windows,
    Linux,
    Unknown,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SignalingMessage {
    PeerJoined {
        peer_id: Uuid,
    },
    PeerLeft {
        peer_id: Uuid,
    },
    Offer {
        from: Uuid,
        to: Uuid,
        sdp: String,
    },
    Answer {
        from: Uuid,
        to: Uuid,
        sdp: String,
    },
    IceCandidate {
        from: Uuid,
        to: Uuid,
        candidate: String,
    },
    Welcome {
        peer_id: Uuid,
        peers: Vec<Uuid>,
    },
}

impl SignalingMessage {
    /// The message's wire tag, the same string serde writes as `"type"`.
    /// Use this, never `{:?}`, when logging a message: `Debug` would print
    /// SDP and ICE payloads, which must never be logged (D9).
    pub fn type_name(&self) -> &'static str {
        // Every variant is listed with no `_` arm, so adding a variant
        // without a name here is a compile error.
        match self {
            SignalingMessage::PeerJoined { .. } => "peer_joined",
            SignalingMessage::PeerLeft { .. } => "peer_left",
            SignalingMessage::Offer { .. } => "offer",
            SignalingMessage::Answer { .. } => "answer",
            SignalingMessage::IceCandidate { .. } => "ice_candidate",
            SignalingMessage::Welcome { .. } => "welcome",
        }
    }
}

/// A message a client may send. Server-only messages such as `welcome` fail to parse.
/// No `from` field: the server sets it from the connection (never trust client identity).
/// No `Debug`, so `{:?}` can't leak an SDP or candidate into a log (D9).
#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientMessage {
    Offer { to: Uuid, sdp: String },
    Answer { to: Uuid, sdp: String },
    IceCandidate { to: Uuid, candidate: String },
}

impl ClientMessage {
    /// The message's wire tag. Use this when logging, as for `SignalingMessage`.
    pub fn type_name(&self) -> &'static str {
        match self {
            ClientMessage::Offer { .. } => "offer",
            ClientMessage::Answer { .. } => "answer",
            ClientMessage::IceCandidate { .. } => "ice_candidate",
        }
    }

    /// For a relay message, its recipient and the message to deliver, sent `from`
    /// the given peer. `None` for a message that isn't relayed.
    pub fn into_relay(self, from: Uuid) -> Option<(Uuid, SignalingMessage)> {
        match self {
            ClientMessage::Offer { to, sdp } => Some((
                to,
                SignalingMessage::Offer {
                    from: from,
                    to: to,
                    sdp: sdp,
                },
            )),
            ClientMessage::Answer { to, sdp } => Some((
                to,
                SignalingMessage::Answer {
                    from: from,
                    to: to,
                    sdp: sdp,
                },
            )),
            ClientMessage::IceCandidate { to, candidate } => Some((
                to,
                SignalingMessage::IceCandidate {
                    from: from,
                    to: to,
                    candidate: candidate,
                },
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one_of_each_variant() -> Vec<SignalingMessage> {
        let id = Uuid::new_v4();
        vec![
            SignalingMessage::PeerJoined { peer_id: id },
            SignalingMessage::PeerLeft { peer_id: id },
            SignalingMessage::Offer {
                from: id,
                to: id,
                sdp: String::new(),
            },
            SignalingMessage::Answer {
                from: id,
                to: id,
                sdp: String::new(),
            },
            SignalingMessage::IceCandidate {
                from: id,
                to: id,
                candidate: String::new(),
            },
            SignalingMessage::Welcome {
                peer_id: id,
                peers: Vec::new(),
            },
        ]
    }

    #[test]
    fn type_name_matches_serialized_tag() {
        for message in one_of_each_variant() {
            let json: serde_json::Value = serde_json::to_value(&message)
                .expect("SignalingMessage should always serialize to JSON");
            assert_eq!(json["type"], message.type_name());
        }
    }

    // ClientMessage. It has no Debug, so these tests use matches! and is_err().

    fn parse(json: &str) -> Result<ClientMessage, serde_json::Error> {
        serde_json::from_str::<ClientMessage>(json)
    }

    #[test]
    fn client_message_parses_each_relay_type() {
        let to = Uuid::new_v4();
        let offer = format!(r#"{{"type":"offer","to":"{to}","sdp":"v=0"}}"#);
        let answer = format!(r#"{{"type":"answer","to":"{to}","sdp":"v=0"}}"#);
        let ice = format!(r#"{{"type":"ice_candidate","to":"{to}","candidate":"c"}}"#);

        assert!(matches!(parse(&offer), Ok(ClientMessage::Offer { .. })));
        assert!(matches!(parse(&answer), Ok(ClientMessage::Answer { .. })));
        assert!(matches!(
            parse(&ice),
            Ok(ClientMessage::IceCandidate { .. })
        ));
    }

    #[test]
    fn client_message_type_name_matches_its_tag() {
        let to = Uuid::new_v4();
        for tag in ["offer", "answer"] {
            let json = format!(r#"{{"type":"{tag}","to":"{to}","sdp":""}}"#);
            assert_eq!(parse(&json).unwrap().type_name(), tag);
        }
        let json = format!(r#"{{"type":"ice_candidate","to":"{to}","candidate":""}}"#);
        assert_eq!(parse(&json).unwrap().type_name(), "ice_candidate");
    }

    #[test]
    fn client_message_rejects_server_only_and_unknown_types() {
        let id = Uuid::new_v4();
        let rejected = [
            format!(r#"{{"type":"welcome","peer_id":"{id}","peers":[]}}"#),
            format!(r#"{{"type":"peer_joined","peer_id":"{id}"}}"#),
            format!(r#"{{"type":"peer_left","peer_id":"{id}"}}"#),
            format!(r#"{{"type":"no_such_type","to":"{id}"}}"#),
            r#"{"to":"x","sdp":""}"#.to_string(),
            "not json".to_string(),
        ];
        for json in rejected {
            assert!(parse(&json).is_err(), "should reject {json}");
        }
    }

    #[test]
    fn client_message_rejects_a_missing_or_malformed_to() {
        assert!(parse(r#"{"type":"offer","sdp":""}"#).is_err());
        assert!(parse(r#"{"type":"offer","to":"not-a-uuid","sdp":""}"#).is_err());
        assert!(parse(r#"{"type":"offer","to":42,"sdp":""}"#).is_err());
    }

    #[test]
    fn client_message_ignores_a_from_sent_by_the_client() {
        let to = Uuid::new_v4();
        let forged = Uuid::new_v4();
        let real = Uuid::new_v4();
        for from_value in [format!(r#""{forged}""#), "123".to_string()] {
            let json = format!(r#"{{"type":"offer","from":{from_value},"to":"{to}","sdp":"v=0"}}"#);
            let (recipient, relayed) = parse(&json).unwrap().into_relay(real).unwrap();
            assert_eq!(recipient, to);
            match relayed {
                SignalingMessage::Offer { from, .. } => assert_eq!(from, real),
                other => panic!("expected offer, got {}", other.type_name()),
            }
        }
    }

    #[test]
    fn into_relay_sets_from_and_keeps_to_and_payload() {
        let to = Uuid::new_v4();
        let from = Uuid::new_v4();
        let message = ClientMessage::IceCandidate {
            to: to,
            candidate: "candidate:1".to_string(),
        };

        let (recipient, relayed) = message.into_relay(from).unwrap();

        assert_eq!(recipient, to);
        match relayed {
            SignalingMessage::IceCandidate {
                from: relayed_from,
                to: relayed_to,
                candidate,
            } => {
                assert_eq!(relayed_from, from);
                assert_eq!(relayed_to, to);
                assert_eq!(candidate, "candidate:1");
            }
            other => panic!("expected ice_candidate, got {}", other.type_name()),
        }
    }

    #[test]
    fn relayed_offer_json_is_pinned() {
        let from = Uuid::parse_str("00000000-0000-4000-8000-000000000001").unwrap();
        let to = Uuid::parse_str("00000000-0000-4000-8000-000000000002").unwrap();
        let message = SignalingMessage::Offer {
            from: from,
            to: to,
            sdp: "v=0".to_string(),
        };

        let json = serde_json::to_value(&message).unwrap();

        assert_eq!(
            json,
            serde_json::json!({
                "type": "offer",
                "from": "00000000-0000-4000-8000-000000000001",
                "to": "00000000-0000-4000-8000-000000000002",
                "sdp": "v=0",
            })
        );
    }

    #[test]
    fn relayed_answer_json_is_pinned() {
        let from = Uuid::parse_str("00000000-0000-4000-8000-000000000001").unwrap();
        let to = Uuid::parse_str("00000000-0000-4000-8000-000000000002").unwrap();
        let message = SignalingMessage::Answer {
            from: from,
            to: to,
            sdp: "v=0".to_string(),
        };

        let json = serde_json::to_value(&message).unwrap();

        assert_eq!(
            json,
            serde_json::json!({
                "type": "answer",
                "from": "00000000-0000-4000-8000-000000000001",
                "to": "00000000-0000-4000-8000-000000000002",
                "sdp": "v=0",
            })
        );
    }

    #[test]
    fn relayed_ice_candidate_json_is_pinned() {
        let from = Uuid::parse_str("00000000-0000-4000-8000-000000000001").unwrap();
        let to = Uuid::parse_str("00000000-0000-4000-8000-000000000002").unwrap();
        let message = SignalingMessage::IceCandidate {
            from: from,
            to: to,
            candidate: "candidate:1".to_string(),
        };

        let json = serde_json::to_value(&message).unwrap();

        assert_eq!(
            json,
            serde_json::json!({
                "type": "ice_candidate",
                "from": "00000000-0000-4000-8000-000000000001",
                "to": "00000000-0000-4000-8000-000000000002",
                "candidate": "candidate:1",
            })
        );
    }
}
