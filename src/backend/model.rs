use serde::{Deserialize, Serialize};

#[derive(Serialize,Deserialize,Debug)]
pub struct ChatMessage {
    pub code: String
}

#[derive(Serialize,Deserialize,Debug)]
pub struct QueryParam {
    pub room_id:String,
    pub user_id:String,
}

#[derive(Serialize, Clone)]
#[serde(tag = "msg_type", rename_all = "snake_case")]
pub enum ServerMessage {
    Code { room_id: String, code: String },
    Count { count: usize },
}

// this will be used for caching
#[derive(Debug,Clone)]
pub struct Client {
    pub user_id:String,
    pub sender: tokio::sync::mpsc::UnboundedSender<axum::extract::ws::Message>
}