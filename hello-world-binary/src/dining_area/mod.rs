pub(super) fn order_apple() {
    println!("Ordering an apple!...");
    //absolute path
    //    crate::kitchen_area::make_dish("Apple".to_string());
    //For relative path
    super::kitchen_area::chef::make_dish("Apple".to_string()).unwrap();
}
