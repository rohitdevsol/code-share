use std::sync::Arc;
use tokio::sync::Mutex;
use axum::Extension;
use axum::extract::{Query, WebSocketUpgrade};
use axum::extract::ws::{Message, WebSocket};
use axum::response::IntoResponse;
use tokio::sync::mpsc;
use crate::cache::Cache;
use crate::model::{ChatMessage, Client, QueryParam, Response};

pub async fn ws_handler(
   Extension(cache): Extension<Arc<Cache>>,
   ws:WebSocketUpgrade,
   Query(params):Query<QueryParam>
)-> impl IntoResponse {

    ws.on_upgrade(move |socket| handle_socket(socket,cache,params))
}

async fn handle_socket(socket:WebSocket, cache:Arc<Cache>, query_param: QueryParam)  {

    let (tx, mut rx) = mpsc::unbounded_channel();
    let socket = Arc::new(Mutex::new(socket));

    cache.add_client(
        query_param.room_id.clone(),
        Client{
            user_id:query_param.user_id.clone(),
            sender:tx
        }
    );

    loop {
        tokio::select! {
            Some(msg) = rx.recv() => {
                println!("Sending message to client");
                let mut socket = socket.lock().await;
                if socket.send(msg).await.is_err(){
                    println!("Error sending message to client. closing connection");
                    break;
                }
            }
            result = async {
                let mut socket = socket.lock().await;
                socket.recv().await
            }=>{
                match result{
                    Some(Ok(msg))=>{
                        match msg {
                            Message::Text(txt)=>{
                                println!("Received text message:{}",txt);
                                if let Ok(new_msg) = serde_json::from_str::<ChatMessage>(&txt){
                                    cache.add_data(
                                        query_param.room_id.clone(),
                                        new_msg.code.clone()
                                    );
                                    //check what clients are connected
                                    if let Some(clients) = cache.get_client(&query_param.room_id){
                                        for client in clients {
                                            println!("Broadcasting message to {:?}",client.user_id);
                                            let response = Response {
                                                room_id:query_param.room_id.clone(),
                                                code:new_msg.code.clone()
                                            };

                                            let _ = client.sender.send(Message::text(serde_json::to_string(&response).unwrap()));
                                        }
                                    }
                                    // if there are no clients connected
                                    else {
                                        print!("No clients found in room:{}",query_param.room_id);
                                    }
                                }else {
                                    //we are not able to parse the msg
                                    println!("Failed to deserialize message: {}",txt);
                                }
                            }
                            Message::Close(_)=>{
                                println!("Client Disconnected");
                            }
                            _=>{}
                        }
                    }
                    _ => break
                }
            }
        }
    }

}