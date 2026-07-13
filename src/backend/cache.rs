use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use crate::model::Client;


#[derive(Clone)]
pub struct Cache {
    //room id with all the users
    client_cache: Arc<Mutex<HashMap<String, Vec<Client>>>>,

    // should be redis ideally
    data_cache:Arc<Mutex<HashMap<String, String>>>
}

impl Cache {
    pub fn new() -> Self {
        Self {
            client_cache: Arc::new(Mutex::new(HashMap::new())),
            data_cache: Arc::new(Mutex::new(HashMap::new()))
        }
    }
    pub fn add_data(&self, room_id:String,data:String ) {
        let mut cache = self.data_cache.lock().unwrap();
        cache.insert(room_id, data);
    }

    pub fn get_data(&self, room_id:&String) -> Option<String> {
        let cache = self.data_cache.lock().unwrap();
        cache.get(room_id).map(|data| data.clone())
    }

    pub fn add_client(&self, room_id:String, client: Client) {
        let mut rooms = self.client_cache.lock().unwrap();
        rooms.entry(room_id).or_insert_with(Vec::new).push(client);
    }

    pub fn get_client(&self, room_id: &str) -> Option<Vec<Client>> {
        let cache = self.client_cache.lock().unwrap();
        cache.get(room_id).cloned()
    }

    pub fn remove_client(&self, room_id: &str, user_id: &str) {
        let mut rooms = self.client_cache.lock().unwrap();
        if let Some(clients) = rooms.get_mut(room_id) {
            clients.retain(|c| c.user_id != user_id);
            if clients.is_empty() {
                rooms.remove(room_id);
            }
        }
    }

    pub fn get_client_count(&self, room_id: &str) -> usize {
        let cache = self.client_cache.lock().unwrap();
        cache.get(room_id).map(|v| v.len()).unwrap_or(0)
    }
}