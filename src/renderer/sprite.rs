#[derive(Debug ,  Clone  )]
pub struct Sprite {

    pub texture_path : String , 
    pub width : u32 , 
    pub height : u32 , 

}

impl Sprite  {

    pub fn new (  texture_path : &str  , width : u32 ,  height : u32  ) -> Self  {
            Sprite  {
                texture_path :  texture_path.to_string() , 
                width : width  , 
                height : height 
                
            }
    }
}

