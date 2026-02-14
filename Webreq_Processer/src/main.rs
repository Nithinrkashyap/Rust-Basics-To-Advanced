use std::collections::VecDeque;

use reqwest::Error;

struct WebRequestProcessor {
    Urls: VecDeque<String>,
}

impl WebRequestProcessor {
    pub fn new() -> Self {
        Self {
            Urls: VecDeque::new(),
        }
    }

    fn add_url(&mut self, url: String) {
        self.Urls.push_back(url);
    }

    async fn download(url: &str) -> Result<String, Error> {
        let response = reqwest::get(url).await?;
        let content = response.text().await?;
        Ok(content)
    }

    async fn start_requests(&self) {
        let mut Tasks_handler = vec![];
        for url in self.Urls.iter().rev() {
            let url_clone = url.clone();

            let task_handler = tokio::spawn(async move {
                match WebRequestProcessor::download(&url_clone).await {
                    Ok(content) => {
                        println!("Downloaded {} bytes from {}", content.len(), url_clone);
                    }
                    Err(e) => eprintln!("Error downloading {}: {}", url_clone, e),
                }
            });

            Tasks_handler.push(task_handler);
        }

        for task in Tasks_handler {
            let _ = task.await;
        }
    }
}

#[tokio::main]
async fn main() {
    let mut processor = WebRequestProcessor::new();

    processor.add_url("https://jsonplaceholder.typicode.com/posts/1".to_string());
    processor.add_url("https://jsonplaceholder.typicode.com/posts/2".to_string());

    processor.start_requests().await;
}
