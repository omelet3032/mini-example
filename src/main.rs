mod timer;

use crate::timer::PomoTimerState;
use std::io::{self, Write};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::{self};
use std::time::Duration;


fn main() {
    eprintln!("텍스트를 입력하세요. 종료하려면 ':wq'를 입력하세요.");

    let (tx, rx): (Sender<PomoTimerCommand>, Receiver<PomoTimerCommand>) = mpsc::channel();

    let timer_handle = thread::spawn(move || {
        let work_duration = Duration::from_secs(10);
        let mut timer = timer::PomoTimer::new(work_duration);

        'outer: while let Ok(command) = rx.recv() {
            match command {
                PomoTimerCommand::Start => {
                    println!("타이머가 시작됩니다!");
                    timer.start();

                    loop {
                        if let Ok(command) = rx.try_recv() {
                            match command {
                                PomoTimerCommand::Paused => {
                                    timer.stop();
                                    dbg!(timer.state);
                                    break;
                                }
                                PomoTimerCommand::Resume => timer.start(),
                                PomoTimerCommand::Initialize => {
                                    timer.reset();
                                    println!("초기화 시간 : {}", timer);
                                    break
                                }
                                // PomoTimerCommand::Quit => break,
                                PomoTimerCommand::Quit => break 'outer,
                                // PomoTimerCommand::Quit => return,
                                _ => {}
                            }
                        }

                        if timer.state == PomoTimerState::Working {
                            timer.update();
                        }

                        if let PomoTimerState::Inactive = timer.state {
                            println!("00:00");
                            thread::sleep(Duration::from_secs(1));
                        } else {
                            println!("{}", timer);
                        }

                        io::stdout().flush().unwrap();
                        // println!("타이머 현재 상태 : {:?}", timer.state);
                        // dbg!(timer.state);
                        if (timer.state == PomoTimerState::Working
                            || timer.state == PomoTimerState::Inactive)
                            && timer.time_left().is_zero()
                        {
                            // println!("timer 상태 : {:?}", timer.state);
                            dbg!(timer.state);
                            println!("타이머가 종료되었습니다");
                            break;
                        }
                        thread::sleep(Duration::from_secs(1));
                    }
                }
                PomoTimerCommand::Quit => {
                    timer.stop();
                    break
                }
                // PomoTimerCommand::Initialize => {
                //     timer.reset();
                //     println!("타이머 초기화 바깥쪽");
                //     continue;
                // }
                _ => {}
            }
            // break
        }
        println!("while 종료");
    });

    let mut all_text = String::new();
    let mut input = String::new();

    loop {
        input.clear();

        io::stdin()
            .read_line(&mut input)
            .expect("입력을 읽는 데 실패했습니다.");

        if input.trim() == ":wq" {
            println!("앱 종료");
            tx.send(PomoTimerCommand::Quit).unwrap();
            break;
        } else if input.trim() == ":p" {
            println!("타이머 일시 정지");
            tx.send(PomoTimerCommand::Paused).unwrap();
        } else if input.trim() == ":r" {
            println!("타이머 재개");
            tx.send(PomoTimerCommand::Resume).unwrap();
        } else if input.trim() == ":c" {
            println!("타이머 초기화");
            tx.send(PomoTimerCommand::Initialize).unwrap();
        } else if input.trim() == ":s" {
            println!("타이머 시작");
            tx.send(PomoTimerCommand::Start).unwrap();
        } 

        all_text.push_str(&input);
    }

    println!("글쓰기 종료!");

    timer_handle.join().unwrap();
    println!("종료되엇는지");
}

enum PomoTimerCommand {
    Start,
    Paused,
    Resume,
    Initialize,
    Quit,
}
