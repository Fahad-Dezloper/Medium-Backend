use jsonwebtoken::{encode, errors::Error, EncodingKey, Header};
use poem::{delete, get, handler, listener::TcpListener, patch, post, web::{Json, Path}, Route, Server};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use once_cell::sync::Lazy;
use std::{string, sync::RwLock};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Blogs {
    id: String,
    user_id: String,
    title: String,
    description: String
}

static GLOBAL_IDS: Lazy<RwLock<Vec<String>>> = Lazy::new(|| RwLock::new(Vec::new()));
static GLOBAL_BLOGS: Lazy<RwLock<Vec<Blogs>>> = Lazy::new(|| RwLock::new(Vec::new()));

#[handler]
fn hello(Path(name): Path<String>) -> String {
    format!("hello: {}", name)
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub exp: usize
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateUserRequest {
    pub username: String,
    pub password: String
}

#[derive(Debug, Serialize)]
pub struct CreateUserResponse {
    pub id: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AuthUserRequest {
    pub id: String,
}

#[derive(Debug, Serialize)]
pub struct AuthUserResponse {
    pub token: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AddBlogRequest {
    pub id: String,
    pub title: String,
    pub description: String
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GetMyBlogRequest {
    pub id: String
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UpdateMyBlogRequest {
    pub id: String,
    pub title: String,
    pub description: String
}

#[handler]
async fn signup(Json(payload): Json<CreateUserRequest>) -> Json<CreateUserResponse> {
    let id = Uuid::new_v4().to_string();
    let mut ID = GLOBAL_IDS.write().unwrap();
    ID.push(id.clone());
    Json(CreateUserResponse { id })
}

#[handler]
async fn signin(Json(payload): Json<AuthUserRequest>) -> Json<AuthUserResponse> {
    let ID = GLOBAL_IDS.read().unwrap();
    for s in ID.iter() {
        if s == &payload.id {
            let claims = Claims { 
                sub: payload.id, 
                exp : 2000000000
            };
            let my_secret = "wassupbaby";
        
            let token = encode(&Header::default(), &claims, &EncodingKey::from_secret(my_secret.as_ref())).unwrap();
        
            println!("{}", s);
            return Json(AuthUserResponse { token });
        }
    }
    Json(AuthUserResponse { token: "wrong value".to_string() })
}

#[handler]
async fn allBlogs() -> Json<Vec<Blogs>> {
    let blogs = GLOBAL_BLOGS.read().unwrap();
    if blogs.is_empty() {
        return Json(vec![]);
    }
    Json(blogs.to_vec())
}

#[handler]
async fn addBlog(Json(payload): Json<AddBlogRequest>) -> Json<String> {
    println!("add blogs {} : {} : {}", payload.id, payload.title, payload.description);
    let ID = GLOBAL_IDS.read().unwrap();
    for s in ID.iter() {
        if s == &payload.id {
            let id = Uuid::new_v4().to_string();
            let new_blog = Blogs {
                id: id.clone(),
                user_id: payload.id.clone(),
                title: payload.title.clone(),
                description: payload.description.clone()
            };
            drop(ID);
            let mut blogs = GLOBAL_BLOGS.write().unwrap();
            blogs.push(new_blog);
            return Json("Blog added successfully".to_string());
        }
    }
    Json("This User ID doesn't exist".to_string())
}

#[handler]
async fn myBlogs(Json(payload): Json<GetMyBlogRequest>) -> Json<Vec<Blogs>> {
    let blogs = GLOBAL_BLOGS.read().unwrap();
    if blogs.is_empty() {
        return Json(vec![]);
    }
    
    let user_blogs: Vec<Blogs> = blogs.iter()
        .filter(|blog| blog.user_id == payload.id)
        .cloned()
        .collect();
    
    Json(user_blogs)
}

#[handler]
async fn updateBlog(Json(payload): Json<UpdateMyBlogRequest>) -> Json<String> {
    let mut blogs = GLOBAL_BLOGS.write().unwrap();
    println!("here i am {} {}", payload.id, payload.title);
    for blog in blogs.iter_mut() {
        if blog.id == payload.id {
            blog.title = payload.title.clone();
            blog.description = payload.description.clone();
            return Json("Content Updated successfully".to_string());
        }
    }
    Json("Blog not found".to_string())
}

#[handler]
async fn deleteBlog(Json(payload): Json<GetMyBlogRequest>) -> Json<String> {
    let mut blogs = GLOBAL_BLOGS.write().unwrap();

    let initial_len = blogs.len();
    blogs.retain(|blog| blog.id != payload.id);
    
    if blogs.len() < initial_len {
        Json("Deleted Blog Successfully".to_string())
    } else {
        Json("Blog not found".to_string())
    }
}



#[tokio::main]
async fn main() -> Result<(), std::io::Error> {
    let app = Route::new()
                        .at("/hello/:name", get(hello))
                        .at("/signup", post(signup))
                        .at("/signin", post(signin))
                        .at("/getBlogs", get(allBlogs))
                        .at("/addBlog", post(addBlog))
                        .at("/getMyBlogs", get(myBlogs))
                        .at("/updateBlog", patch(updateBlog))
                        .at("/deleteBlog", delete(deleteBlog));
    Server::new(TcpListener::bind("0.0.0.0:3000"))
        .run(app)
        .await
}