use crate::ecs::{World , System} ; 

use super::time::{Time , DeltaTime } ; 

use std::time::{Instant} ; 


pub struct Engine {
    systems  : Vec<Box<dyn System>>  , 
    time : Time 

}


impl Engine {

    pub fn new() -> Self {
            Engine {
                    systems : Vec::new ()  , 
                    time : Time::new() 

            }
    }


    pub fn add_system(&mut self , system : Box<dyn System> ) {
        println!("➕ Added system: {}", system.name());
        self.systems.push(system);
    }



    pub fn update(&mut self , world : &mut World ) -> Result<() , Box<dyn std::error::Error>> {
            self.time.update() ;  
            let delta = self.time.delta() ; 
            println!("⏱️  Delta time: {:.4}s", delta.as_secs_f32());
            for system in &mut self.systems  {
                    system.update(world)? ; 
            }
            Ok (())  

    }




}