#[cfg(test)]
mod tests {

    #[tokio::test]
    async fn foo() {

        let client = reqwest::Client::new();

        let body = r##"
        {
            "model": "deepseek-v4-flash",
            "messages": [
                {"role": "system", "content": "You are a helpful assistant."},
                {"role": "user", "content": "Hello!"}
            ],
            "thinking": {"type": "enabled"},
            "reasoning_effort": "high",
            "stream": false
        }
        "##;

        let resp = client.post("https://api.deepseek.com/chat/completions")
            .header(reqwest::header::CONTENT_TYPE, "application/json")
            .header(reqwest::header::AUTHORIZATION, "Bearer SK-PLACEHOLDER")
            .body(body)
            .send()
            .await.unwrap();

        let resp_text = resp.text().await.unwrap();

        println!("{resp_text}");
        

    }

}