use serde::{Serialize, Deserialize};

#[derive(Deserialize)]
pub struct CreateClient{
    pub name:String,
    pub profession:String,
    pub age:i16,
    pub income:f64,
    pub birth_place:String,
    pub designation:String
}

#[derive(Serialize)]
pub struct ClientResponse{
    pub id: uuid::Uuid,
    pub name:String,
    pub profession:String,
    pub age:i16,
    pub income:f64,
    pub birth_place:String,
    pub designation:String
}