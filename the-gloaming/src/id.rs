
macro_rules! make_id {
  ($id:ident,$id_ctr:ident) => {
    #[derive(Clone,Copy,Eq,PartialEq,Hash,Debug)]
    pub struct $id(u32);
    pub static $id_ctr: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(1);
    impl std::fmt::Display for $id { fn fmt(&self,f:&mut std::fmt::Formatter)->std::fmt::Result{write!(f,"{:?}",self)} }
    impl $id {
      pub fn new() -> Self {
        let i = $id_ctr.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        $id(i)
      }
    }
  }
}

make_id!(FactionId,FACTION_COUNTER);
make_id!(CreatureId,CREATURE_COUNTER);
