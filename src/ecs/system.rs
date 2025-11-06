
use super::World ;

pub trait System  {
    fn name (&self) -> &str ; 
    fn update (&mut self , world : &mut World ) -> Result<() , Box<dyn std::error::Error>> ; 

}