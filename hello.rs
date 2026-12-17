// fn main(){
//     println!("Hello Boss!");
    
//     // primitive data types
//     let a: i32 = 3;
//     println!("Value of a = {}",a);
    
//     let letter: char ='b';
//     println!("Letter choosen was {}",letter);

//     // Arrays

//     let number: [i32; 5] = [1,2,3,4,5];
//     println!("Array values: {:?}",number);

//     let fruits: [&str; 5] = ["Apple", "Banana", "Mango", "Kiwi", "Guava"];
//     println!("Fruits array values: {:?}",fruits);

//     // Tuple

//     // string and string slice 
//     let human: (String, i32, bool) = ("Bharadwaj".to_string(), 23, true);
//     println!("Human tuple: {:?}",human);

//     let my_mix_tuple = ("Kratos", 23, false, [2,24,31,131]);
//     println!("My mix tuple: {:?}",my_mix_tuple);

    

//     // OWNERSHIP 
//     let s1 = String::from("RUST");
//     let len = calculate_length(&s1);
//     println!("Length of {} is {}",s1,len);
//     }  


//     fn calculate_length(s: &String) -> usize {
//         s.len()
//     }

// fn main(){
//     let s1 = String::from("RUST");
//     let s2 = s1;

//     // println!("{}",s1);
//     println!("{}",s2);
// }