#[derive(Debug)]
struct Employee {
    name: String,
    hours_worked: f64,
    hourly_wage: f64,
}

impl Employee {
    fn employee_calculator(&self) {
        if self.hours_worked < 0.00
            || !self.hours_worked.is_finite()
            || self.hourly_wage <= 0.00
            || !self.hourly_wage.is_finite()
        {
            println!("ERROR");
            return;
        }

        println!("Name: {}", self.name);
        println!("hours_worked: {}", self.hours_worked);
        println!("hourly_wage: {:.2}", self.hourly_wage);

        if self.hours_worked > 40.00 {
            let overtime_hours_worked = self.hours_worked - 40.00;
            let overtime_rate = self.hourly_wage * 1.5;
            let total_overtime_paid = overtime_rate * overtime_hours_worked;
            println!(
                "Weekly Salary: {:.2}",
                total_overtime_paid + (self.hourly_wage * 40.00)
            );
        } else {
            println!("Weekly Salary: {:.2}", self.hourly_wage * self.hours_worked);
        }
    }
}

fn main() {
    let james = Employee {
        name: String::from("James Deen"),
        hours_worked: 45.00,
        hourly_wage: 20.00,
    };

    james.employee_calculator();
}
