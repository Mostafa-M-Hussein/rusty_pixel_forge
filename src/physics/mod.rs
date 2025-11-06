pub  mod vector ; 
pub mod rigibody ; 
pub mod collision ; 

pub use vector::Vector2 ; 

pub use rigibody::RigiBody ; 

pub use collision::Collider ; 

use crate::ecs::{World , System } ; 


pub struct PhysicsSystem ; 


   impl PhysicsSystem {


    pub fn new  () -> Self  {
            PhysicsSystem 
    }

    }  

impl System for PhysicsSystem {

    fn name(&self) -> &str  {
            "PhysiscsSystem" 
    } 


    fn update (&mut self , world : &mut World ) -> Result<() , Box<dyn std::error::Error>> {
            let entities = world.entites_with_component::<RigiBody>() ; 
            for entity in entities {
                if let Some(rb) =  world.get_component_mut::<RigiBody>(entity) {
                    rb.update(0.016) ; 
                }
            } 
        println!("  ⚙️  Physics updated");
        Ok(())
    }


}