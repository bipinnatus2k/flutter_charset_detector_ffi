pub mod api;
mod frb_generated;

#[cfg(test)]
mod tests {
    use crate::api::simple::init_app;

    

    #[test]
    fn test_app_initialization() {
        // 不期望发生panic
        init_app();
    }
}
