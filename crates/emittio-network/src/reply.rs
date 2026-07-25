use bytes::{Bytes, BytesMut};
use serde::{Deserialize, Serialize, de::DeserializeOwned};

use crate::{actor::NetworkActorHandle, error::NetworkError, peer::PeerId, query::Query};

/// Network-level reply struct
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Reply {
    /// Raw bytes
    pub bytes: Bytes,
    /// Query instance the reply is bounded to
    pub query_id: u16,
}

impl Reply {
    pub fn parse<T: Replyable>(&self) -> Result<T, postcard::Error> {
        Ok(postcard::from_bytes(&self.bytes)?)
    }
}

pub trait Replyable: Serialize + DeserializeOwned {
    fn reply_to(&self, peer_id: PeerId, q: &Query, network: &NetworkActorHandle) -> impl Future<Output = Result<(), NetworkError>> {
        async move {
            let mut bytes = BytesMut::new();

            postcard::to_slice(self, &mut bytes[..])?;
            
            let r = Reply {
                bytes: bytes.freeze(),
                query_id: q.query_id,
            };

            network.reply(peer_id, r).await??;

            Ok(())
        }
    }
}

impl<T: Serialize + DeserializeOwned> Replyable for T {}