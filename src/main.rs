use anymap::AnyMap ; 
use steven_rust_uv:: {
    Engine ,
    World ,
    Entity  ,
    Vector2 ,
    RigiBody ,        
    Sprite ,
    physics::PhysicsSystem ,
    renderer::RenderSystem 

} ; 

fn main()  -> steven_rust_uv::GameResult<()> {
    println!("🎮 Pixel Forge Engine Starting...\n");
    
    let mut world = World::new() ; 


    let player = create_player(&mut world)?; 

    
    let enemy = create_enemy(&mut wolrd , Vector2::new(100.0 , 100.0))? ; 
    
    println!("Created {:?} entities", world.entity_count()); 

    let mut   engine = Engine::new() ; 

    engine.add_system(Box::new( PhysicsSystem::new() )) ; 

    engine.add_system(Box::new( PhysicsSystem::new() )) ; 


    for frame in 0..5 {
            println!("\n --- Frame {} --- " , frame  ) ; 
            engine.update(&mut frame )? ; 



    }
    println!("\n✅ Engine demonstration complete!");
    Ok(()) 

}



pub fn create_player(world : &mut World ) -> steven_rust_uv::GameResult<Entity> {
    
    let entity = world.create_entity()  ; 
    world.add_component(entity  ,  RigiBody::new (
        Vector2::new(50.0 , 50.0 ) , 
        Vector2::new(5.0 , 0.0 ) , 
        1.0 
    ))? ; 

    world.add_component(entity, Sprite::new("player.png", 32, 32))?;
    println!("🎯 Created player entity: {:?}", entity);
    Ok(entity)

}


pub fn create_enemy( world : &mut World  , position : Vector2 ) -> steven_rust_uv::GameResult<Entity>
{
    let entity = world.create_entity()  ; 
    world.add_component(entity , RigiBody::new ( 
            position  , 
            Vector2::zero() , 
            1.0 

    )) ; 

    world.add_component(entity, Sprite::new("enemy.png", 32, 32))?;
    println!("👾 Created enemy entity: {:?}", entity);
    Ok(entity) 

    
}

