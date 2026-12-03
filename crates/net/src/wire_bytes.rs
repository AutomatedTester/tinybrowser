// https://postcard.jamesmunns.com/wire-format — `serialize_bytes` is one length varint plus a memcpy; serde's `Vec<u8>` impl walks `serialize_seq` one element at a time
pub mod vec_u8 {
    use std::fmt;

    use serde::de::{self, Visitor};
    use serde::{Deserializer, Serializer};

    pub fn serialize<S>(bytes: &[u8], serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_bytes(bytes)
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Vec<u8>, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_bytes(BytesVisitor)
    }

    struct BytesVisitor;

    impl Visitor<'_> for BytesVisitor {
        type Value = Vec<u8>;

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
            formatter.write_str("a byte string")
        }

        fn visit_bytes<E>(self, value: &[u8]) -> Result<Self::Value, E>
        where
            E: de::Error,
        {
            Ok(value.to_vec())
        }

        fn visit_byte_buf<E>(self, value: Vec<u8>) -> Result<Self::Value, E>
        where
            E: de::Error,
        {
            Ok(value)
        }
    }

    #[cfg(test)]
    mod tests {
        use serde::{Deserialize, Serialize};

        #[derive(Debug, PartialEq, Serialize, Deserialize)]
        struct Payload {
            #[serde(with = "super")]
            bytes: Vec<u8>,
        }

        #[test]
        fn a_byte_payload_round_trips_as_one_wire_block() {
            let payload = vec![0xa5; 1024 * 1024];
            let encoded = postcard::to_allocvec(&Payload {
                bytes: payload.clone(),
            })
            .expect("encode");
            assert_eq!(
                encoded,
                postcard::to_allocvec(&payload).expect("naive encoding"),
                "the wire form is the same length varint and raw bytes"
            );

            let decoded: Payload = postcard::from_bytes(&encoded).expect("decode");
            assert_eq!(decoded.bytes, payload);
        }
    }
}
