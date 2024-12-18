use levenberg_marquardt::{LeastSquaresProblem, LevenbergMarquardt};
use nalgebra::{Matrix3x2, Owned, U2, U3, Vector2, Vector3};
use crate::constants::CAR_HEIGHT;

pub fn lma_solver(constants: Vector3<f64>, coefficients: Vector3<f64>, previous_location: (f64, f64)) -> (f64, f64, f64) {
    struct LMNLLSSolver {
        constants: Vector3<f64>,
        coefficients: Vector3<f64>,
        parameters: Vector2<f64>,
    }

    impl LeastSquaresProblem<f64, U3, U2> for LMNLLSSolver {
        type ResidualStorage = Owned<f64, U3>;
        type JacobianStorage = Owned<f64, U3, U2>;
        type ParameterStorage = Owned<f64, U2>;

        fn set_params(&mut self, p: &Vector2<f64>) {
            self.parameters.copy_from(p);
        }

        fn params(&self) -> Vector2<f64> { self.parameters }

        fn residuals(&self) -> Option<Vector3<f64>> {
            let [x, y] = [self.parameters.x, self.parameters.y];

            let residual1 = self.constants[0] + self.coefficients[0] * (x.powi(2) + y.powi(2) + CAR_HEIGHT.powi(2)).sqrt() - x;
            let residual2 = self.constants[1] + self.coefficients[1] * (x.powi(2) + y.powi(2) + CAR_HEIGHT.powi(2)).sqrt() - y;
            let residual3 = self.constants[2] + self.coefficients[2] * (x.powi(2) + y.powi(2) + CAR_HEIGHT.powi(2)).sqrt() + CAR_HEIGHT;

            let residual_vector = Vector3::new(residual1, residual2, residual3);

            Some(residual_vector)
        }

        fn jacobian(&self) -> Option<Matrix3x2<f64>> {
            let [x, y] = [self.parameters.x, self.parameters.y];

            let d1_x = self.coefficients[0] * (x / ((x.powi(2) + y.powi(2) + CAR_HEIGHT.powi(2)).sqrt())) - 1.0;
            let d1_y = self.coefficients[0] * (y / ((x.powi(2) + y.powi(2) + CAR_HEIGHT.powi(2)).sqrt()));

            let d2_x = self.coefficients[1] * (x / ((x.powi(2) + y.powi(2) + CAR_HEIGHT.powi(2)).sqrt()));
            let d2_y = self.coefficients[1] * (y / ((x.powi(2) + y.powi(2) + CAR_HEIGHT.powi(2)).sqrt())) - 1.0;

            let d3_x = self.coefficients[2] * (x / ((x.powi(2) + y.powi(2) + CAR_HEIGHT.powi(2)).sqrt()));
            let d3_y = self.coefficients[2] * (y / ((x.powi(2) + y.powi(2) + CAR_HEIGHT.powi(2)).sqrt()));

            Some(Matrix3x2::new(
                d1_x, d1_y,
                d2_x, d2_y,
                d3_x, d3_y,
            ))
        }
    }

    let problem = LMNLLSSolver {
        constants,
        coefficients,
        parameters: Vector2::new(previous_location.0, previous_location.1),
    };

    let (result, report) = LevenbergMarquardt::new().minimize(problem);

    // println!("----------------SOLVED----------------");
    // println!("|          Iterations: {:0>3}           |", report.number_of_evaluations);
    // println!("|            Error: {:.3}            |", report.objective_function);
    // println!("|   Coordinates: x: {:.3}, y:{:.3}   |", result.parameters.x, result.parameters.y);
    // println!("--------------------------------------");

    // println!("Time elapsed: {:?}", timer.elapsed());

    (result.parameters.x, result.parameters.y, report.objective_function)
}