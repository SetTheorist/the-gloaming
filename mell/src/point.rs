
////////////////////////////////////////////////////////////////////////////////
#[derive(Clone,Copy,Eq,PartialEq,Hash,Default)]
pub struct P { pub x:i16, pub y:i16 }

impl std::fmt::Debug for P{fn fmt(&self,f:&mut std::fmt::Formatter)->std::fmt::Result{write!(f,"({},{})",self.x,self.y)}}
impl std::fmt::Display for P{fn fmt(&self,f:&mut std::fmt::Formatter)->std::fmt::Result{write!(f,"({},{})",self.x,self.y)}}
impl From<(i16,i16)> for P {fn from((x,y):(i16,i16))->Self{P{x,y}}}
impl From<(i32,i32)> for P {fn from((x,y):(i32,i32))->Self{P{x:x as i16,y:y as i16}}}
impl From<&(i16,i16)> for P {fn from(&(x,y):&(i16,i16))->Self{P{x,y}}}
impl From<&(i32,i32)> for P {fn from(&(x,y):&(i32,i32))->Self{P{x:x as i16,y:y as i16}}}

const impl std::ops::Add<P> for P {type Output=P; fn add(self,p:P)->Self::Output{P{x:self.x+p.x,y:self.y+p.y}}}
const impl std::ops::Add<&P> for P {type Output=P; fn add(self,p:&P)->Self::Output{P{x:self.x+p.x,y:self.y+p.y}}}
const impl std::ops::Add<(i16,i16)> for P {type Output=P; fn add(self,(x,y):(i16,i16))->Self::Output{P{x:self.x+x,y:self.y+y}}}
const impl std::ops::Add<&(i16,i16)> for P {type Output=P; fn add(self,&(x,y):&(i16,i16))->Self::Output{P{x:self.x+x,y:self.y+y}}}
const impl std::ops::Add<P> for &P {type Output=P; fn add(self,p:P)->Self::Output{P{x:self.x+p.x,y:self.y+p.y}}}
const impl std::ops::Add<&P> for &P {type Output=P; fn add(self,p:&P)->Self::Output{P{x:self.x+p.x,y:self.y+p.y}}}
const impl std::ops::Add<(i16,i16)> for &P {type Output=P; fn add(self,(x,y):(i16,i16))->Self::Output{P{x:self.x+x,y:self.y+y}}}
const impl std::ops::Add<&(i16,i16)> for &P {type Output=P; fn add(self,&(x,y):&(i16,i16))->Self::Output{P{x:self.x+x,y:self.y+y}}}

const impl std::ops::Sub<P> for P {type Output=P; fn sub(self,p:P)->Self::Output{P{x:self.x-p.x,y:self.y-p.y}}}
const impl std::ops::Sub<&P> for P {type Output=P; fn sub(self,p:&P)->Self::Output{P{x:self.x-p.x,y:self.y-p.y}}}
const impl std::ops::Sub<P> for &P {type Output=P; fn sub(self,p:P)->Self::Output{P{x:self.x-p.x,y:self.y-p.y}}}
const impl std::ops::Sub<&P> for &P {type Output=P; fn sub(self,p:&P)->Self::Output{P{x:self.x-p.x,y:self.y-p.y}}}
const impl std::ops::Sub<(i16,i16)> for P {type Output=P; fn sub(self,(x,y):(i16,i16))->Self::Output{P{x:self.x-x,y:self.y-y}}}
const impl std::ops::Sub<&(i16,i16)> for P {type Output=P; fn sub(self,&(x,y):&(i16,i16))->Self::Output{P{x:self.x-x,y:self.y-y}}}
const impl std::ops::Sub<(i16,i16)> for &P {type Output=P; fn sub(self,(x,y):(i16,i16))->Self::Output{P{x:self.x-x,y:self.y-y}}}
const impl std::ops::Sub<&(i16,i16)> for &P {type Output=P; fn sub(self,&(x,y):&(i16,i16))->Self::Output{P{x:self.x-x,y:self.y-y}}}

const impl std::ops::Mul<i16> for P {type Output=P; fn mul(self,s:i16)->Self::Output{P{x:self.x*s,y:self.y*s}}}
const impl std::ops::Mul<&i16> for P {type Output=P; fn mul(self,s:&i16)->Self::Output{P{x:self.x*s,y:self.y*s}}}
const impl std::ops::Mul<i16> for &P {type Output=P; fn mul(self,s:i16)->Self::Output{P{x:self.x*s,y:self.y*s}}}
const impl std::ops::Mul<&i16> for &P {type Output=P; fn mul(self,s:&i16)->Self::Output{P{x:self.x*s,y:self.y*s}}}

const impl std::ops::Div<i16> for P {type Output=P; fn div(self,s:i16)->Self::Output{P{x:self.x*s,y:self.y*s}}}
const impl std::ops::Div<&i16> for P {type Output=P; fn div(self,s:&i16)->Self::Output{P{x:self.x*s,y:self.y*s}}}
const impl std::ops::Div<i16> for &P {type Output=P; fn div(self,s:i16)->Self::Output{P{x:self.x*s,y:self.y*s}}}
const impl std::ops::Div<&i16> for &P {type Output=P; fn div(self,s:&i16)->Self::Output{P{x:self.x*s,y:self.y*s}}}

impl P {
  pub const D4: [P;4] = [P{x:1,y:0},P{x:0,y:1},P{x:-1,y:0},P{x:0,y:-1}];
  pub const D8: [P;8] = [P{x:1,y:0},P{x:1,y:1},P{x:0,y:1},P{x:-1,y:1},P{x:-1,y:0},P{x:-1,y:-1},P{x:0,y:-1},P{x:1,y:-1}];
  #[inline] pub const fn new(x:i16,y:i16)->Self{P{x,y}}
  #[inline] pub const fn pmin(self,p:P)->P{P{x:if self.x<=p.x{self.x}else{p.x},y:if self.y<=p.y{self.y}else{p.y}}}
  #[inline] pub const fn pmax(self,p:P)->P{P{x:if self.x>=p.x{self.x}else{p.x},y:if self.y>=p.y{self.y}else{p.y}}}
  #[inline] pub const fn dist2(self,p:P)->i64{let dx=(self.x as i64-p.x as i64);let dy=(self.y as i64-p.y as i64);dx*dx+dy*dy}
  #[inline] pub const fn dist_l1(self,p:P)->i64{let dx=(self.x as i64-p.x as i64);let dy=(self.y as i64-p.y as i64);dx.abs()+dy.abs()}
  #[inline] pub       fn dist_linf(self,p:P)->i64{let dx=(self.x as i64-p.x as i64);let dy=(self.y as i64-p.y as i64);dx.abs().max(dy.abs())}
  pub const fn adj4(self) -> [P;4] {[self+P::D4[0],self+P::D4[1],self+P::D4[2],self+P::D4[3]]}
  pub const fn adj8(self) -> [P;8] {[self+P::D8[0],self+P::D8[1],self+P::D8[2],self+P::D8[3],self+P::D8[4],self+P::D8[5],self+P::D8[6],self+P::D8[7]]}
}
