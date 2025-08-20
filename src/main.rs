//fn main() {
   //let x: i32 =1;
   //let y: i64=22;
   //println!("{}",y,)
  // println!("{}",x)
 // let z : i64=58;
 // println!("{}",y+z)

//  let is_male=true;
//  let is_above_18 =false;
//   if is_male {
//     println!("you are male")
    
//   }else{
//     println!("you are not a male")
//   }   

//   if is_male && is_above_18 {
//     print!("you are a legal male")
//   }}

//use std::string;

// fn main(){
//      let is_below  = false;
//      let is_above:bool=true;
//       if is_above{
//         println!("yes its above 20")
//       } else {
//         println!("yes its below 20")
//       }  if is_above&& is_below{
//         println!("its in middle")
//       }
// }
// fn main(){
//     //let heloo =String:: from("hello world");
//    // println!("{}",heloo)

//     let _moo = String:: from("dffd");
//    // println!("{}",moo)

//     let _voo:String=String:: from("hiiii");
//     //println!("{}",voo);

//     let _roo:String=String:: from("dfsfdsf");
//    // println!("{}",roo);
//    let yoo:String=String:: from("yoooo");
//    println!("{}",yoo)


// }
//fn main(){
//     let _arr:[i32;6]=[1,2,2,4,5,5];
//     //println!("{}",arr.len())

//     let _crr :[i64;6]=[1,2,4,3,5,7];
//    // println!("{}",crr.len())
//    let yrr :[i64;7]=[45,54,74,85,85,45,41];
//    println!("{}",yrr.len())

//}

// fn main(){
//     let mut xs =vec![1,2,3];
//     println!("{}",xs.len());

//     xs.push(5);
//     println!("{}",xs.len())
// }
// 
// fn main(){
//     let a:i32=25;
//     let _b:i32=50;
//     println!("{}",a)
// }

// fn main (){
//     let s = String:: from("hello");
//    let _b:String= String:: from("hello2");
//     println!("{}",s) 
// }
// fn main(){
//     let is_above:bool=false;
//     let is_below:bool=true;

//     if is_above{
//         println!("yes it is")
// }else {
//           println!("it is not")
// }
// if is_above&& is_below{
//     println!("nahh")
// }
// }
// fn main(){
//     let  arr:[i32;5]=[1,3,2,4,5];
//     println!("{}",arr.len())
// } 
// fn main(){
//     let mut sx=vec![1,2,3];
//     println!("{}",sx.len());

//     sx.push(4);
//     println!("{}",sx.len());


// }
//  pub fn main (){
//    let x:i32=94;
//    let is_even = is_check(x);
//    if is_even{
//     println!("{} even",x);
//    }else {
//     println!("{} odd",x)
//    }
//  }

//  pub fn is_check(x:i32) -> bool{
//     return x % 2==0;
  
//  }
//  fn main (){
//     for i in 1..=15{
//         println!("{}",i)
//     }
//  }

//  fn main (){
//    for i in 1..=30{
//     print!("{}",i)
//    }
//  }

// fn main(){
//     for i  in 1..=500{
//         println!("{}",i)
//     }
// }
// fn main() {
//     let str = String::from("Harkirat");
//     let ref1 = &str;
//     let ref2 = &str;

//     println!("{} {}", ref1, ref2);
// }
// fn main() {
//     let mut str = String::from("Harkirat");
//     let ref1 = &mut str;
//     ref1.push_str("Singh");
//     let ref2 = &str;
    
//     println!("{} {}", ref2,ref1);
// }
  
//   fn main(){
//     let s= String:: from("nihal");
//     let len= calculate_length(&s);
//     println!("{}{}",s,len);
//   }
//   fn calculate_length(s:&String) ->usize{
//      s.len()
//   }
// fn main(){
//     let mut s=String::from("nihal");
//     let new= append_chaild( &mut s);
//     println!("{}",new)
// }
// fn append_chaild(s:&mut String) -> &String{
//     s.push_str("wold");
//     s
// }
// fn main(){
//     let num :i32 =54;
//     let rum:i32=74;
//      println!("{}{}" ,num , rum);

//      let _s=String:: from("hello");
//      let r = String:: from("bolo");

//      println!("{}",r)
// }
// fn main(){
//    let str =String:: from("nhialyhfgfh");
//    let (str,lent)=get_len(str);
//    println!("{}", lent);
//    println!("{}",str)

// }
 
//  fn get_len(tr:String)->(usize,String){
//       let len= tr.len();
//       return (len,tr);
//  }

// fn main(){
//    let arr =String::from("ytytytyt");
//    let new=&arr;
//    println!("{} {}",new,arr)
// }


// struct User {
//     active: bool,
//     sign_in_count: u64,
// }

// fn main() {
//     let mut user1 = User {
//         active: true,
//         sign_in_count: 1,
//     };

//     print_name(user1);
//     print!("User 1 username: {}", user1.active); // Error - can not use borrowed value
// }

// fn print_name(user1: User) {
//     print!("User 1 username: {}", user1.active);
// }
// #[derive(Copy, Clone)]
// struct User {
//     active: bool,
//     sign_in_count: u64,
// }

// fn main() {
//     let mut user1 = User {
//         active: true,
//         sign_in_count: 1,
//     };

//     print_name(user1);
//     print!("User 1 username: {}", user1.active); // Error goes away because user1 is copied
// }

// fn print_name(user1: User) {
//     print!("User 1 username: {}", user1.active);
// }
// enum Direction {
//    North,
//    South,
//    East ,
// }

// fn main(){
//  let my_direction= Direction::South;
//  let my=my_direction;
//  move_around(my);
// }
//  fn move_around(dir:Direction){
//     match dir {
//         Direction::North=> println!("north is here"),
//         Direction::South=>println!("south is here"),
//         Direction::East=> println!("east")

//use std::slice::SliceIndex;

        
//     }
//  }
// Define an enum called Shape
// enum Shape {
//     Circle(f64),  // Variant with associated data (radius)
//     Square(f64),  // Variant with associated data (side length)
//     Rectangle(f64, f64),  // Variant with associated data (width, height)
// }

// // Function to calculate area based on the shape
// fn calculate_area(shape: Shape) -> f64 {
//     // calculates the area of the shape 
//    match shape {
//        Shape::Circle(radius)=> radius+1.0,
//        Shape::Rectangle(side1,side2, )=> side1*side2,
//        Shape::Square(side)=> side*side,
       
//    }
// }

// fn main() {
//     // Create instances of different shapes

    

//     let circle = Shape::Circle(5.0);
//     let square = Shape::Square(4.0);
//     let rectangle = Shape::Rectangle(3.0, 6.0);

//      println!("Circle area: {}", calculate_area(circle));
//     println!("Square area: {}", calculate_area(square));
//     println!("Rectangle area: {}", calculate_area(rectangle));
     
// }
// #[derive(Copy, Clone)]
// struct User {
//     active: bool,
//     sign_in_count: u64,
// }

// fn main() {
//     let mut user1 = User {
//         active: true,
//         sign_in_count: 1,
//     };

//     print_name(user1);
//     print!("User 1 username: {}", user1.active); // Error - can not use borrowed value
// }

// fn print_name(user1: User) {
//     print!("User 1 username: {}", user1.active);
// }

// struct Rect{
//     height:u32,
//     width:u32,
//     age:u32,
//     minus:u32
// }

// impl Rect {
//     fn area (&self)->u32{
//         (self.height*self.width)-self.age-self.minus
//     }
// }
// fn main(){
//  let rect =Rect{
//      width:65,
//      height:58,
//      age:3000,
//      minus:700,
//  };

//  println!("ghg{}",rect.area())
// }

// struct Rect {
//     width: u32,
//     height: u32,
//  }
 
//  impl Rect {
//      fn print_str() {
//         println!("Inside the rect struct");
//      }
//  }
 
//  fn main() {
//     Rect::print_str();
//  }

// pub fn main() {
//     let str = String::from("hark irat singh");
//     println!("First name {}", get_first_name(str))
    
// }

// pub fn get_first_name(str: String) -> String {
//     let mut first_name = String::from("");
//     for g in str.chars() {
//         if g == ' ' {
//             break
//         }
//         first_name.push(g);
//     }
//     return first_name;
// }

//use std::{env::SplitPaths, slice::SliceIndex};

// enum Shape {
//    circle(i32),
//    square(i32),
//    rect(i32,i32)
    
// }

// fn calculate_area(shape:Shape) ->i32{
//    match shape {
//        Shape::circle(radius) => radius+radius,
//        Shape::rect(side, side2)=> side*side2,
//        Shape::square(side)=>side+side
//    }

// }
// fn main(){
//   let circle= Shape::circle(5);
//   let rec = Shape::rect(2, 4);
//   let sq= Shape::square(25);

//   println!("{}",calculate_area(circle));
//   println!("{}",calculate_area(rec));
//   print!("{}",calculate_area(sq))
// }
// fn handle_a(s:String)->Option<i32>{
//   for (index ,char) in s.chars().enumerate(){
//       if (char==a){
//          return  Some (index as i32);
//       }
//   }return  None;
// }
// fn main (){
//    let my_str= String::from("nihal");
//   match handle_a(my_str) {
//    Some(index)=>print!("{}",index),
//    None=>print!("thier is nothing")

      
//   }
// }

//use std::f32::consts::PI;

// trait Possible {
//    fn area(&self)->i32;
    
// }

// struct Rect{
//    width:i32,
//    heigth:i32
// }

// impl Possible for Rect {
//    fn area(&self)->i32 {
//     return    self.width*self.heigth
//    }
// }

// struct  Circle{
//    radius:i32
// }

// impl Possible for Circle {
//     fn area(&self)->i32 {
//        return self.radius* self.radius
//     }
// }

// fn print_area_shape<T: Possible>(s:T){
//     println!("{}",s.area())
// }


// fn main(){
//   let r = Rect{
//    width:20,
//    heigth:20
//   };

//   let c= Circle{
//    radius:5
//   };


//   println!("{}",r.area());
//    println!("{}",c.area());
//      print_area_shape(r)
// }

// trait Shape {
//     fn area (&self)->i64;
// }
// struct Rect{
//    width:i64,
//    height:i64,
//    base:i64
// }

// impl Shape for Rect {
//    fn area(&self)->i64{
//      return self.width+self.height+self.base
//    }
    
// }

// struct Square{
//    side:i32,
//    side2:i32
// }

// impl Shape for Square {
//     fn area(&self)->i64{
//       return   (self.side) as i64* (self.side2) as i64
//     }
// }
//  fn check_this<T:Shape> (s:T){
//     println!("{}",s.area());
//  }


// fn main(){
//   let r= Rect{
//    width:25,
//    height:45,
//    base:20
//   };
//   let s=Square{
//    side:54,
//    side2:65
//   };
//  println!("{}",s.area());
//   println!("{}",r.area()); 

//   check_this(s);
//   check_this(r);
// }

use borsh::{BorshDeserialize,BorshSerialize};

#[derive(BorshDeserialize,BorshSerialize,Debug)]

struct Mystruct{
   id:i64,
   data:String,
   v:Vec<u32>
}
fn main(){
   let original=Mystruct{
      id:56,
      data: "Hello, Borsh!".into(),
      v:vec![1,2,3]
   };
  let mut buff=Vec::new();
  let _tuff:Vec<u8>=Vec::new();

  original.serialize(&mut buff).unwrap();
 let new_deserlise=Mystruct::try_from_slice(&mut buff).unwrap();


  println!("{:?}",buff);
println!("{:?}",new_deserlise.data);
}