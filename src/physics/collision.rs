use super::Vector2  ; 


#[derive(Debug , Clone )] 
pub enum Collider {
    Circle { radius : f32 }   , 
    Rectangle {width : f32 , height : f32 }  ,



}

impl Collider { 
    pub fn check_collision(&self , pos_a : Vector2 , other : &Collider  ,  pos_b : Vector2 ) -> bool  {
            match (self , other ) {
                 ( Collider::Circle { radius: r1  } ,  Collider::Circle { radius : r2  }) => {
                    let distance =  (pos_a - pos_b).magnitude()  ; 
                    distance < (r1 + r2)
                 } , 

                 _ => false 


            }
    }

}