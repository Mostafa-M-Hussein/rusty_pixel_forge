use std::time::{Duration ,  Instant }  ; 



#[derive(Debug , Clone , Copy)] 
pub struct DeltaTime(Duration)  ; 



impl DeltaTime {

        pub fn as_secs_f32(&self) -> f32 {
                self.0.as_secs_f32()   

           
        }

}


pub struct Time {
    start : Instant  , 
    last_frame : Instant , 
    delta : DeltaTime 
}


impl Time {
    pub fn  new () -> Self {
        let now = Instant::now() ; 
        Time {
                start :  now  , 
                last_frame : now   , 
                delta : DeltaTime(Duration::from_secs(0))
        }
    }

    pub fn update(&mut self) 
    {
        let now = Instant::now() ; 
        self.delta = DeltaTime( now - self.last_frame ) ; 
        self.last_frame = now ; 

    }

    pub fn delta(&self)  -> DeltaTime  {
        self.delta 
    }
} 