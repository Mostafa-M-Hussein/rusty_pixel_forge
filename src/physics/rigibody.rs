use super::Vector2 ;

#[derive(Debug , Clone)]
pub struct RigiBody {
    pub position : Vector2 , 
    pub velocity : Vector2 , 
    pub mass : f32  , 
    pub gravity_scale : f32 , 
} 


impl RigiBody {

    pub fn new  ( position : Vector2 , velocity : Vector2  , mass : f32)  -> Self   {
            RigiBody {

                        position : position , 
                        velocity : velocity ,  
                        mass : mass , 
                        gravity_scale : 1.0 
            }
    }


    pub fn apply_force ( &mut self  , force : Vector2  )  {
        let acceleration = force * (1.0 / self.mass )  ; 
        self.velocity = self.velocity + acceleration 
    }


    pub fn update(&mut self , delta_time : f32 ) {
        let gravity =  Vector2::new(0.0 , -9.81 ) * self.gravity_scale ; 
        self.apply_force(gravity);

        self.position = self.position + (self.velocity * delta_time ) ;
    }



}