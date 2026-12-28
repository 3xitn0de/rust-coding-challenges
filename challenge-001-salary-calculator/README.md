
# Rust Coding Challenge #001

**Difficulty:** Beginner  
**Language:** Rust  
**Estimated Completion Time:** 20–30 minutes

## Employee Salary Calculator

### Problem Statement

A small company requires a program that calculates an employee's weekly gross salary based on their hourly wage and the number of hours worked.

Employees receive their regular hourly wage for the first 40 hours worked in a week. Any additional hours are considered overtime and must be paid at 1.5 times their regular hourly wage.

The program must reject negative hours or an hourly wage that is zero or negative.

Once the calculation is complete, the program must display the employee's name, hours worked, hourly wage, and total weekly gross salary, with monetary values displayed to two decimal places.

### Example Test Cases

| Hourly Wage | Hours Worked | Expected Salary |
|-------------|--------------|-----------------|
| $25.00 | 40 | $1,000.00 |
| $25.00 | 45 | $1,187.50 |
| $20.00 | 30 | $600.00 |
| $25.00 | 0 | $0.00 |
| $25.00 | -5 | Error |
| $0.00 | 40 | Error |

### Additional Instructions

- Employee information may be hardcoded.
- Interactive user input is not required.
- Use Rust concepts already covered in the course.
- Enums, generics, Option, and Result are not required.
- Complete the PEDAC analysis before writing the implementation.

---

# PEDAC

## P — Problem

### Requirements

- Calculate regular hourly pay for the first 40 hours worked in a week.
- Calculate overtime pay at 1.5 times the regular hourly wage for hours exceeding 40.
- Reject negative hours worked.
- Reject zero or negative hourly wages.
- Reject non-finite numerical inputs as an additional defensive programming measure.
- Display monetary values to two decimal places.

### Inputs

- Employee name
- Hours worked
- Hourly wage

### Outputs

- Employee name
- Hours worked
- Hourly wage
- Total weekly gross salary
- Error message for invalid inputs

## E — Examples and Edge Cases

| Hourly Wage | Hours Worked | Expected Salary |
|-------------|--------------|-----------------|
| $25.00 | 40 | $1,000.00 |
| $25.00 | 45 | $1,187.50 |
| $20.00 | 30 | $600.00 |
| $25.00 | 0 | $0.00 |
| $20.00 | 37.5 | $750.00 |
| $20.00 | 50 | $1,100.00 |
| $25.00 | -5 | Error |
| $0.00 | 40 | Error |
| -$25.00 | 40 | Error |
| $25.00 | NaN | Error |
| $25.00 | Infinity | Error |
| $25.00 | Negative Infinity | Error |
| NaN | 40 | Error |
| Infinity | 40 | Error |
| Negative Infinity | 40 | Error |

## D — Data Structures

| Data Structure / Type | Purpose |
|-----------------------|---------|
| `String` | Stores the employee's name. |
| `f64` | Supports fractional hours, hourly wages, and salary calculations. |
| `struct Employee` | Groups related employee information into a single structured data type. |

The `Employee` struct contains three fields:

- `name: String`
- `hours_worked: f64`
- `hourly_wage: f64`

An implementation block is used to define the `employee_calculator()` method, which borrows the employee instance using `&self`.

## A — Algorithm

1. Create an employee with a name, hours worked, and hourly wage.
2. Validate the hours worked and hourly wage:
   - Hours worked must not be negative.
   - Hourly wage must be greater than zero.
   - Both numerical inputs must be finite.
3. If any validation condition fails, display an error message and exit the method.
4. Display the employee's name, hours worked, and hourly wage.
5. Determine whether the employee worked more than 40 hours.
6. If the employee worked more than 40 hours:
   - Subtract 40 from the total hours worked to determine overtime hours.
   - Multiply the hourly wage by 1.5 to determine the overtime rate.
   - Multiply the overtime hours by the overtime rate to calculate total overtime pay.
   - Calculate regular pay based on 40 hours.
   - Add regular pay and overtime pay together.
7. Otherwise, multiply the total hours worked by the regular hourly wage.
8. Display the total weekly gross salary to two decimal places.

## C — Code

The complete Rust implementation is located in `src/main.rs`.

### Execution

Run the program using:

`cargo run`

### Code Formatting

Format the source code according to Rust's standard formatting conventions:

`cargo fmt`

### Static Analysis

Check the implementation for potential issues and improvements:

`cargo clippy`

### Verification

Verify the implementation against the examples and edge cases listed in the PEDAC analysis.

### Expected Output

For an employee working 45 hours at an hourly wage of $20.00:

```
Name: James Deen
hours_worked: 45
hourly_wage: 20.00
Weekly Salary: 950.00
```

---

## Lessons Learned

### Rust Fundamentals

- Using structs to organize related data.
- Using implementation blocks to define methods.
- Borrowing struct instances using `&self`.
- Using arithmetic operations to perform calculations.
- Using conditional statements to separate regular and overtime calculations.
- Understanding variable scope within conditional blocks.
- Formatting monetary values to two decimal places.

### Problem Solving and Debugging

- Understanding how incorrect calculation logic can result in double-counting overtime pay.
- Separating regular salary calculations from overtime calculations.
- Identifying logical errors by testing different input values.
- Improving code readability through iterative refactoring.
- Moving variables into the scope where they are required.

### Defensive Programming

- Using guard clauses and early returns to reject invalid inputs.
- Using the logical OR operator (`||`) to combine validation conditions.
- Using the logical NOT operator (`!`) to reverse Boolean expressions.
- Understanding NaN, infinity, and non-finite floating-point values.
- Using `.is_finite()` to validate floating-point inputs.
- Recognizing the importance of validating data before processing it.

### Reflection

The primary challenge was correctly separating regular pay from overtime pay. My initial implementation calculated regular pay using all hours worked before adding overtime pay, resulting in overtime hours being counted twice.

Through testing and iterative debugging, I resolved this issue by separating the salary calculations into conditional branches.

I also learned additional defensive programming techniques to reject invalid numerical inputs before performing calculations.

This challenge reinforced the importance of logical problem-solving, input validation, edge-case testing, and writing clean, readable Rust code.
