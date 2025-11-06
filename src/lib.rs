pub mod core;  
pub mod ecs ;   
pub mod physics ; 
pub mod renderer;
pub mod input ; 
pub mod utils ; 


pub use core::{Engine , Time  , DeltaTime  } ; 

pub use  ecs::{Entity , Component , System , World } ; 

pub use physics::{Vector2 ,  RigiBody , Collider } ; 

pub use renderer::{Sprite, Camera};



pub type GameResult<T> = Result<T, Box<dyn std::error::Error>>;

