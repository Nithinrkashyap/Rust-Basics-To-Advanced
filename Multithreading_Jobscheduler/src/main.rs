// struct User {
//     name: String,
//     age: i32,
// }

// impl User {
//     pub fn new() -> Self {
//         Self {
//             name: "Nrk".to_owned(),
//             age: 22,
//         }
//     }
// }

use crossbeam_channel::unbounded;
use std::{
    sync::{Arc, Mutex},
    thread,
};

type JOB = Box<dyn FnOnce() -> String + Send + 'static>;

struct JobScheduler {
    jobs: Arc<Mutex<Vec<JOB>>>,
}

impl JobScheduler {
    pub fn new() -> Self {
        Self {
            jobs: Arc::new(Mutex::new(Vec::new())),
        }
    }

    fn add_job<F>(&self, job: F)
    where
        F: FnOnce() -> String + Send + 'static,
    {
        // let jobs = self.jobs.lock().unwrap();
        // println!("Job lock is {:?}", *jobs);
        let mut jobs = self.jobs.lock().unwrap();

        jobs.push(Box::new(job));
    }

    fn run(&self, Worker_size: i32) {
        let (Sender, Receiver) = unbounded::<String>();

        let mut handles = vec![];
        for _ in 0..Worker_size {
            let Jobs_cloned = Arc::clone(&self.jobs);

            let Thread_Sender_clone = Sender.clone();
            let handle = thread::spawn(move || {
                loop {
                    let job_opt = {
                        let mut jobs = Jobs_cloned.lock().unwrap();
                        if !jobs.is_empty() {
                            Some(jobs.remove(0))
                        } else {
                            None
                        }
                    };

                    if let Some(job) = job_opt {
                        let result = job();
                        Thread_Sender_clone.send(result).unwrap();
                    } else {
                        break;
                    }
                }
            });
            handles.push(handle);
        }

        for handle in handles {
            handle.join().unwrap();
        }

        drop(Sender);

        for msg in Receiver {
            println!("Result is :{}", msg);
        }
    }
}

fn main() {
    let scheduler = JobScheduler::new();

    scheduler.add_job(|| {
        let result = 1 + 2;
        format!("Job 1 result: {}", result)
    });

    scheduler.add_job(|| {
        let result = 10 * 2;
        format!("Job 2 result: {}", result)
    });

    //Number of worker threads 3

    scheduler.run(3);

    // let user = User::new();
    // println!("User name is : {}, age is : {}", user.name, user.age);
}
