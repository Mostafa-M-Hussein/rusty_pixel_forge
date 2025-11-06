use std::collections::HashMap ; 
use std::any::{Any , TypeId } ; 
use uuid::Uuid;
use std::option::{Option} ; 


#[derive(Debug , Clone  , Copy , PartialEq , Eq  , Hash )]  
pub struct Entity(Uuid) ; 

impl Entity {

     pub fn new () -> Self {
            Self(Uuid::new_v4())  

     }

}




pub struct World {
    entities : Vec<Entity>  , 
    components : HashMap<TypeId , HashMap<Entity , Box<dyn Any>>>  


}


impl World {

    pub fn new() -> Self {
            World {
                    entities : Vec::new()  , 
                    components : HashMap::new() 

            }
    }


    pub fn create_entity(&mut self) -> Entity {
        let entity = Entity::new() ; 
        self.entities.push(entity) ;
        entity 

    }

    pub fn add_component<T : 'static> (&mut self , entity : Entity ,  component : T ) -> Result<() , String > {

            let type_id = TypeId::of::<T> () ; 

            let storage = self.components.entry(type_id).or_insert_with(HashMap::new) ; 

            storage.insert(entity ,  Box::new(component)) ;   

            Ok(())   
    }



    pub fn get_component<T : 'static>(  &self , entity  :   Entity ) -> Option<&T>  {
            let type_id = TypeId::of::<T>() ; 
            self.components.get(&type_id)?.get(&entity)?.downcast_ref::<T>()    

    }   



    pub fn get_component_mut<T : 'static> (&mut self  ,  entity : Entity   ) -> Option<&mut T> {
             let type_id = TypeId::of::<T>() ; 
             self.components.get_mut(&type_id)?.get_mut(&entity)?.downcast_mut::<T>()     
    }



    pub fn entites_with_component<T :  'static > (&self)  -> Vec<Entity>  {

        let type_id = TypeId::of::<T> () ;  
        if let Some(storage ) = self.components.get(&type_id) {
                storage.keys().copied().collect()  

        }   else {
                    Vec::new()  

        }

    }


    pub fn entity_count (&self)    {
        self.entities.len() ; 
    } 

    
}