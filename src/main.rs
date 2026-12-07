use sigmaos_proxy_manager::{Proxy, ProxyManager, ProxyType};
use std::path::PathBuf;
use std::process;

fn state_path() -> PathBuf {
    dirs::state_dir()
        .map(|p| p.join("sigmaos/proxy-manager.json"))
        .unwrap_or_else(|| PathBuf::from("/var/lib/sigmaos/proxy-manager.json"))
}

fn parse_kind(s: &str) -> ProxyType {
    match s {
        "http" => ProxyType::Http,
        "https" => ProxyType::Https,
        "socks4" => ProxyType::Socks4,
        "socks5" => ProxyType::Socks5,
        _ => ProxyType::Http,
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <command> [args]", args[0]);
        eprintln!("Commands: add, remove, list, set-system, set-app, path");
        process::exit(1);
    }

    let mut mgr = ProxyManager::new(state_path())?;

    match args[1].as_str() {
        "add" => {
            if args.len() < 5 {
                eprintln!("Usage: {} add <id> <host> <port> [kind]", args[0]);
                process::exit(1);
            }
            let proxy = Proxy {
                id: args[2].clone(),
                kind: parse_kind(args.get(5).unwrap_or(&"http".to_string())),
                host: args[3].clone(),
                port: args[4].parse()?,
                username: None,
                password: None,
                enabled: true,
                bypass: vec![],
            };
            mgr.add_proxy(proxy);
            mgr.save()?;
            println!("Proxy added");
        }
        "remove" => {
            if args.len() < 3 {
                eprintln!("Usage: {} remove <id>", args[0]);
                process::exit(1);
            }
            mgr.remove_proxy(&args[2])?;
            mgr.save()?;
            println!("Proxy removed");
        }
        "list" => {
            for p in mgr.proxies.values() {
                println!(
                    "{} {:?}://{}:{} - enabled: {}",
                    p.id, p.kind, p.host, p.port, p.enabled
                );
            }
        }
        "set-system" => {
            if args.len() < 3 {
                eprintln!("Usage: {} set-system <proxy-id>", args[0]);
                process::exit(1);
            }
            mgr.set_system_proxy(&args[2])?;
            mgr.save()?;
            println!("System proxy set");
        }
        "set-app" => {
            if args.len() < 4 {
                eprintln!("Usage: {} set-app <app-id> <proxy-id>", args[0]);
                process::exit(1);
            }
            mgr.set_app_proxy(args[2].clone(), args[3].clone());
            mgr.save()?;
            println!("App proxy set");
        }
        "path" => println!("{}", state_path().display()),
        _ => {
            eprintln!("Unknown command: {}", args[1]);
            process::exit(1);
        }
    }
    Ok(())
}
