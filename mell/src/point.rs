
////////////////////////////////////////////////////////////////////////////////
#[derive(Clone,Copy,Eq,PartialEq,Hash,Default)]
pub struct P { pub x:i16, pub y:i16 }

impl std::fmt::Debug for P{fn fmt(&self,f:&mut std::fmt::Formatter)->std::fmt::Result{write!(f,"({},{})",self.x,self.y)}}
impl std::fmt::Display for P{fn fmt(&self,f:&mut std::fmt::Formatter)->std::fmt::Result{write!(f,"({},{})",self.x,self.y)}}
impl From<(i16,i16)> for P {fn from((x,y):(i16,i16))->Self{P{x,y}}}
impl From<(i32,i32)> for P {fn from((x,y):(i32,i32))->Self{P{x:x as i16,y:y as i16}}}
impl From<&(i16,i16)> for P {fn from(&(x,y):&(i16,i16))->Self{P{x,y}}}
impl From<&(i32,i32)> for P {fn from(&(x,y):&(i32,i32))->Self{P{x:x as i16,y:y as i16}}}

impl std::ops::Add<P> for P {type Output=P; fn add(self,p:P)->Self::Output{P{x:self.x+p.x,y:self.y+p.y}}}
impl std::ops::Add<&P> for P {type Output=P; fn add(self,p:&P)->Self::Output{P{x:self.x+p.x,y:self.y+p.y}}}
impl std::ops::Add<(i16,i16)> for P {type Output=P; fn add(self,(x,y):(i16,i16))->Self::Output{P{x:self.x+x,y:self.y+y}}}
impl std::ops::Add<&(i16,i16)> for P {type Output=P; fn add(self,&(x,y):&(i16,i16))->Self::Output{P{x:self.x+x,y:self.y+y}}}
impl std::ops::Add<P> for &P {type Output=P; fn add(self,p:P)->Self::Output{P{x:self.x+p.x,y:self.y+p.y}}}
impl std::ops::Add<&P> for &P {type Output=P; fn add(self,p:&P)->Self::Output{P{x:self.x+p.x,y:self.y+p.y}}}
impl std::ops::Add<(i16,i16)> for &P {type Output=P; fn add(self,(x,y):(i16,i16))->Self::Output{P{x:self.x+x,y:self.y+y}}}
impl std::ops::Add<&(i16,i16)> for &P {type Output=P; fn add(self,&(x,y):&(i16,i16))->Self::Output{P{x:self.x+x,y:self.y+y}}}

impl std::ops::Sub<P> for P {type Output=P; fn sub(self,p:P)->Self::Output{P{x:self.x-p.x,y:self.y-p.y}}}
impl std::ops::Sub<&P> for P {type Output=P; fn sub(self,p:&P)->Self::Output{P{x:self.x-p.x,y:self.y-p.y}}}
impl std::ops::Sub<P> for &P {type Output=P; fn sub(self,p:P)->Self::Output{P{x:self.x-p.x,y:self.y-p.y}}}
impl std::ops::Sub<&P> for &P {type Output=P; fn sub(self,p:&P)->Self::Output{P{x:self.x-p.x,y:self.y-p.y}}}
impl std::ops::Sub<(i16,i16)> for P {type Output=P; fn sub(self,(x,y):(i16,i16))->Self::Output{P{x:self.x-x,y:self.y-y}}}
impl std::ops::Sub<&(i16,i16)> for P {type Output=P; fn sub(self,&(x,y):&(i16,i16))->Self::Output{P{x:self.x-x,y:self.y-y}}}
impl std::ops::Sub<(i16,i16)> for &P {type Output=P; fn sub(self,(x,y):(i16,i16))->Self::Output{P{x:self.x-x,y:self.y-y}}}
impl std::ops::Sub<&(i16,i16)> for &P {type Output=P; fn sub(self,&(x,y):&(i16,i16))->Self::Output{P{x:self.x-x,y:self.y-y}}}

impl std::ops::Mul<i16> for P {type Output=P; fn mul(self,s:i16)->Self::Output{P{x:self.x*s,y:self.y*s}}}
impl std::ops::Mul<&i16> for P {type Output=P; fn mul(self,s:&i16)->Self::Output{P{x:self.x*s,y:self.y*s}}}
impl std::ops::Mul<i16> for &P {type Output=P; fn mul(self,s:i16)->Self::Output{P{x:self.x*s,y:self.y*s}}}
impl std::ops::Mul<&i16> for &P {type Output=P; fn mul(self,s:&i16)->Self::Output{P{x:self.x*s,y:self.y*s}}}

impl std::ops::Div<i16> for P {type Output=P; fn div(self,s:i16)->Self::Output{P{x:self.x*s,y:self.y*s}}}
impl std::ops::Div<&i16> for P {type Output=P; fn div(self,s:&i16)->Self::Output{P{x:self.x*s,y:self.y*s}}}
impl std::ops::Div<i16> for &P {type Output=P; fn div(self,s:i16)->Self::Output{P{x:self.x*s,y:self.y*s}}}
impl std::ops::Div<&i16> for &P {type Output=P; fn div(self,s:&i16)->Self::Output{P{x:self.x*s,y:self.y*s}}}

impl P {
  const D4: [P;4] = [P{x:1,y:0},P{x:0,y:1},P{x:-1,y:0},P{x:0,y:-1}];
  const D8: [P;8] = [P{x:1,y:0},P{x:1,y:1},P{x:0,y:1},P{x:-1,y:1},P{x:-1,y:0},P{x:-1,y:-1},P{x:0,y:-1},P{x:1,y:-1}];
  pub const fn new(x:i16,y:i16)->Self{P{x,y}}
}
