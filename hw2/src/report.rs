pub trait Report {
    fn report(&self) -> String;

    fn print_report(&self) {
        print!("{}", self.report());
    }
}
