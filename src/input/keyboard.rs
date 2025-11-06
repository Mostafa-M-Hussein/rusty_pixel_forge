use std::collections::HashSet ; 

#[derive(Debug  , Clone , Copy , PartialEq , Eq , Hash)]
pub enum Key {
    W , A ,  S , D , Space , Escape 
}



pub struct Keyboard {
    pressed_keys : HashSet<Key>   
}

impl Keyboard {
    
    pub fn new () -> Self  {
        Keyboard {
            pressed_keys : HashSet::new() 
        }

    }


    pub fn is_pressed(&self , key : Key ) -> bool {
        self.pressed_keys.contains(&key)

    }

    pub fn press (&mut self , key : Key )  {
        self.pressed_keys.insert(key)  ; 

    }

    pub fn release(&mut self , key : Key ) {
        self.pressed_keys.remove(&key) ; 

    }
}