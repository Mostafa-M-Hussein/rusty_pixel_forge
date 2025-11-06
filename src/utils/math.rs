use std::cmp::PartialOrd ;


pub fn clamb <T : PartialOrd> (value : T , min : T , max : T ) -> T {
        if value < min {
            min 
        } else if value > max {
                max 
        }
        else {
            value 
        }

}


pub fn lerp ( a : f32  , b : f32 , t : f32 ) -> f32 {
    a + (b - a ) * t  
}