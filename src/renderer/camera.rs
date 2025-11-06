use crate::physics::Vector2  ;

#[derive(Debug  , Clone ) ]
pub struct Camera {
    pub position : Vector2 , 
    pub zoom : f32 , 
}

impl Camera {
    pub fn new (position : Vector2 ) -> Self {
        Camera {
                position , 
                zoom  : 1.0 
        }
    }

}