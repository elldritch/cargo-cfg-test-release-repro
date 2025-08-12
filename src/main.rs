fn main() {
    say();
}

fn say() {
    if cfg!(debug_assertions) {
        println!("🧐 This is a debug build!");
    } else {
        println!("👷 Production build here!");
    }

    if cfg!(test) {
        println!("✅ Hello, I'm a test!");
    } else {
        println!("❌ Not a test!");
    }

    println!("RELEASE_MODE={}", env!("RELEASE_MODE"));
    println!("TEST_MODE={}", env!("TEST_MODE"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_say() {
        say();
    }
}
