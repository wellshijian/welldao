fn main() {
    let url = "https://github.com/wellshijian/welldao/releases/download/v0.6.80/wellshijian-portable.zip";
    let proxy = "http://127.0.0.1:10808";
    let agent = ureq::AgentBuilder::new()
        .try_proxy_from_env(false)
        .timeout_connect(std::time::Duration::from_secs(6))
        .timeout_read(std::time::Duration::from_secs(15))
        .timeout_write(std::time::Duration::from_secs(15))
        .proxy(ureq::Proxy::new(proxy).unwrap())
        .build();

    for prefix in ["https://ghgo.de5.net/", ""] {
        let full = format!("{prefix}{url}");
        println!("Testing {full} ...");
        match agent.get(&full).set("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36").call() {
            Ok(resp) => {
                println!("  STATUS={} final={}", resp.status(), resp.get_url());
                use std::io::Read;
                let mut buf = Vec::new();
                match resp.into_reader().read_to_end(&mut buf) {
                    Ok(n) => println!("  READ OK: {n} bytes"),
                    Err(e) => println!("  READ ERR: {e}"),
                }
            }
            Err(e) => println!("  CALL ERR: {e:?}"),
        }
    }
}
