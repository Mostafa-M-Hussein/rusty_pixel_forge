pub mod camera;
pub mod sprite;

pub use camera::Camera;
pub use sprite::Sprite;


use crate::ecs::{World , System} ; 
use crate::physics::RigiBody ; 


pub struct RenderSystem  ; 


impl RenderSystem {
    pub fn new () -> Self {
            RenderSystem 
    }

}


impl System  for RenderSystem 

{

    fn name (&self) -> &str {
        "RenderSystem" 
    }

    fn update(&mut self , world : &mut World ) -> Result <() , Box <dyn std::error::Error>>  {
        let entities = world.entites_with_component::<Sprite>() ; 
            for entity in entities  {
                if let ( Some(sprite) , Some(rb)) =   (
                    world.get_component::<Sprite>(entity) , 
                    world.get_component::<RigiBody>(entity) ,  

                ) {
                        println!("  🎨 Rendering {} at ({:.1}, {:.1})", 
                        sprite.texture_path, rb.position.x, rb.position.y);
                }

                
            

    } 
    Ok(())  
 
} 




}