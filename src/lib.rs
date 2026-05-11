mod config;
mod models;
pub mod handlers;
pub mod services;
pub mod blockchain;
pub mod db;
pub mod utils;

pub use config::Config;

#[cfg(test)]
mod tests {
    #[test]
    fn it_works() {
        let result = 2 + 2;
        assert_eq!(result, 4);
    }
}
