/*
Rust错误处理概述
在大部分情况下编译时会提示错误并处理
错误类型：可恢复，如文件未找到
        不可恢复，bug，如访问超出索引范围
Rust里没有异常机制，对可恢复错误，Result<T,E>
                 对不可恢复错误，panic!
*/

/*
panic!
执行时，程序打印错误信息
      展开(unwind)、清理调用栈
      退出程序
默认情况下，panic!执行时，程序展开调用栈，即Rust沿着调用栈往回走，清理每个遇到的函数中的数据，这个工作量大
                      或终止调用栈，即不进行清理，直接终止程序，内存需要OS来清理
想让二进制文件更小，可以将展开调用栈设置为终止调用栈
在Cargo.toml文件中适当的profile部分设置 panic='abort'
可以通过调用panic!的函数的回溯信息来定位引起问题的代码
通过设置环境变量BUST_BACKTRACE可以得到回溯信息
*/

/*
result枚举
与option枚举一样由prelude(预导入)带入作用域
enum Result<T,E>
{
    Ok(T),
    Err(E)
}
T是操作成功情况下，Ok变体里返回的数据类型
E是操作失败情况下，Err变体里返回的数据类型
使用match表达式来处理result的返回值
匹配不同的错误
result有很多方法：接收闭包(closure)作为参数，使用match实现，用于简化代码
unwarp方法：match表达式的快捷方法
expect方法：与unwarp方法类似，但是可以指定报错信息
传播错误：将错误返回给调用者
?运算符：传播错误的一种快捷方式
若result为Ok,则Ok中的值就是表达式的结果，然后程序继续执行
若result为Err，则Err就是整个函数的返回值，就像return
？与from函数：Trait std::convert::From上的from函数，用于不同错误类型之间的转换
被？作用的错误会隐式的被from函数处理
当？调用from函数时，所接受的错误类型会被转化为当前函数返回类型所定义的错误类型
主要用于针对不同的错误类型返回同一种错误类型
？运算符只能用于返回值为result的函数
*/

/*
在定义可能失败的函数时，建议返回result
否则panic!
例如：演示某些概念，如unwarp
     原型代码，如unwarp,expect
     测试代码

*/

use std::fs::File;
use std::io::ErrorKind;
use std::io;
use std::io::Read;
use std::error::Error;

fn main() //->Result<(),Box<dyn Error>>
{
    // let v=vec![1,2,3];
    // v[99];

    let f=File::open("helllo.txt");
    // let ff=match f
    // {
    //     Ok(fc)=>fc,
    //     Err(error)=>panic!("Error opening file {:?}",error)
    // };
    // //效果同上
    // let ff=File::open("hello.txt").unwrap();
    // let ff=File::open("hello.txt").expect("无法打开文件hello.txt");

    let f=match f
    {
        Ok(file)=>file,
        Err(error)=>match error.kind()
        {
            ErrorKind::NotFound=>match File::create("hello.txt")
            {
                Ok(fc)=>fc,
                Err(e)=>panic!("Error creating file {:?}",e)
            },
            oe=>panic!("Error opening flie {:?}",oe),
        }
    };

    //使用result的方法，效果同上使用match
    let f=File::open("hello.txt").unwrap_or_else(|error|
    {
        if error.kind()==ErrorKind::NotFound
        {
            File::create("hello.txt").unwrap_or_else(|error|
            {
                panic!("Error creating file {:?}",error)
            })
        }
        else 
        {
            panic!("Error opening file {:?}",error)
        }
    });

    let result=read_username_from_file();
}

// fn read_username_from_file() ->Result<String,io::Error>
// {
//     let f=File::open("hello.txt");

//     let mut f=match f
//     {
//         Ok(file)=>file,
//         Err(error)=>return Err(error)
//     };
//     let mut s=String::from("hello");
//     match f.read_to_string(&mut s)
//     {
//         Ok(_)=>Ok(s),
//         Err(e)=>Err(e)
//     }
// }

fn read_username_from_file() ->Result<String,io::Error>
{
    
    let mut s=String::new();
    File::open("hello.txt")?.read_to_string(&mut s)?;
    Ok(s)
}