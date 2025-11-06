use std::ops::{Add , Sub , Mul , Div } ; 



#[derive(Debug , Clone , Copy , PartialEq )] 
pub struct Vector2 {
        pub x : f32 , 
        pub y : f32 

}

impl Vector2 {

    pub fn new (x : f32 , y : f32 ) -> Self  {
            Vector2 {x , y} 
    }

    pub fn zero() -> Self {
        Vector2  { 
                x : 0.0 , 
                y : 0.0 
         }

    }

    pub fn magnitude (&self) -> f32 {
        (self.x * self.x + self.y * self.y ).sqrt()  
    }
    


    pub fn normalize(&self) -> Self {
        let mag = self.magnitude() ; 
        if mag > 0.0 {
            Vector2 {
                 x : self.x / mag  , 
                 y :  self.y / mag 
            }
        } else {
            Vector2::zero() 

        }

    }

}



impl Add for Vector2 {

    type Output = Vector2 ; 

    fn add(  self  , other : Vector2 )  -> Vector2 {
            Vector2  {
                    x  : self.x  + other.x , 
                    y : self.y + other.y 
            } 
    } 

}



impl Sub  for Vector2 {
    
    type Output = Vector2 ; 

    fn sub(  self  , other : Vector2 )  -> Vector2 {
            Vector2  {
                    x  : self.x -  other.x , 
                    y : self.y -  other.y 
            } 
    } 

}




impl Mul<f32>   for Vector2 {
    
    type Output = Vector2 ; 

    fn mul(  self  , scaler  : f32  )  -> Vector2 {
            Vector2  {
                    x  : self.x  *  scaler  , 
                    y : self.y  *   scaler 
            } 
    } 

}
