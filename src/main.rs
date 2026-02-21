use std::env;
use std::error::Error;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::{str, thread};

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();
    let addr = &args[1];
    echo_server(addr)?;
    Ok(())
}

fn echo_server(address: &str) -> Result<(), Box<dyn Error>> {
    // 1. リッスンモードのソケットを指定のアドレスで作成
    // この時点でパケットは生成されない
    let listener = TcpListener::bind(address)?;
    loop {
        // 2. スレッドをブロックし、クライアントからのコネクション確立要求を待機する
        // TCPスリーウェイハンドシェイクを通してコネクションが確立されたらブロッックを解除する。
        let (mut stream, _) = listener.accept()?;
        // 3. 新たにスレッドを生成し起動する
        // メインスレッドは2に戻り、新たなスレッドは4へ移る
        thread::spawn(move || {
            let mut buffer = [0u8; 1024];
            loop {
                // 4. スレッドをブロックし、データの受信を待機する
                // 受信を行うとブロックを解除し、確認応答をクライアントに送信する
                let nbytes = stream.read(&mut buffer).unwrap();
                // 6. クライアントから切断要求雨が送られてきたら、生成された各スレッドが終了処理を行い、
                // 2で生成されたソケットを破棄する
                if nbytes == 0 {
                    return;
                }
                print!("{}", str::from_utf8(&buffer[..nbytes]).unwrap());
                // 5. クライアントにデータを送信する
                // クライアントからは確認応答を受信する
                stream.write_all(&buffer[..nbytes]).unwrap();
            }
        });
    }
}
