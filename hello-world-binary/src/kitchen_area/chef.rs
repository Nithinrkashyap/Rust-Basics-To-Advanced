use anyhow::{Result, bail};

pub(crate) fn make_dish(dish: String) -> Result<()> {
    if dish == "apple" || dish == "Apple" {
        println!("Preparing {}", dish);
        super::waiter::serve_dish(dish);
        Ok(())
    } else {
        bail!("were are not going to make dish other than apple");
    }
}
