mod p1ProgramStructure;
use std::io::stdin;

fn main() {
    /*
    知识点目录
    1.let
    2.mut
    3.创建一个空的String字符串实例，赋值给变量
    */

    // 帮我写中文注释
    /*
        3,let mut msg = String::new();：
        使用 let 声明一个可变变量 msg，类型为 String，并调用 String::new() 创建一个空的字符串实例
        1,let 关键字
        作用：用于声明变量
        特点：在 Rust 中声明局部变量必须使用 let 关键字
        示例：let msg = String::new(); 声明一个不可变变量 msg
        2,mut 关键字
        作用：表示变量是可变的（mutable）
        特点：Rust 中变量默认是不可变的，需要显式添加 mut 才能修改变量内容
        示例：let mut msg = String::new(); 声明一个可变变量 msg
    */
    let mut msg = String::new();
    println!("Please enter message：");

    // 因为The Rust Prelude特性，std可以直接使用。
    // std::io::stdin().read_line(&mut msg).unwrap();
    // 也可以显式导入后使用方法
    stdin().read_line(&mut msg).unwrap();
    println!("Message is {}",msg);

    println!("Hello, world!");

}

// crate
// -- library crate (1)
// -- binary crate (n)  --也叫可执行crate
/*
一个项目只能有一个library crate
但是可以有多个binary crate

我们这个main.rs就是binary crate， 这个main则是这个binary crate可执行文件的入口点。

 */