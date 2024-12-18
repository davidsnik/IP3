use std::ops::Mul;
use nalgebra::{Matrix4x3, OMatrix, U1, U3, U4, Vector4};
use crate::constants::{MIC1_POS, MIC2_POS, MIC3_POS, MIC4_POS, MIC5_POS};

pub fn solver_precomputations() -> (OMatrix<f64, U4, U3>, OMatrix<f64, U3, U4>){
    let a_matrix: OMatrix<f64, U4, U3> = Matrix4x3::from_row_slice(&[
        MIC2_POS.0-MIC1_POS.0, MIC2_POS.1-MIC1_POS.1, MIC2_POS.2-MIC1_POS.2,
        MIC3_POS.0-MIC1_POS.0, MIC3_POS.1-MIC1_POS.1, MIC3_POS.2-MIC1_POS.2,
        MIC4_POS.0-MIC1_POS.0, MIC4_POS.1-MIC1_POS.1, MIC4_POS.2-MIC1_POS.2,
        MIC5_POS.0-MIC1_POS.0, MIC5_POS.1-MIC1_POS.1, MIC5_POS.2-MIC1_POS.2,
    ]);

    // Note that the usage of unwrap is warranted here, as I know for sure that this matrix is invertible
    let matrix_transpose_product = a_matrix.tr_mul(&a_matrix).try_inverse().unwrap();
    let precomputed_least_squares_result = matrix_transpose_product.mul(&a_matrix.transpose()).scale(0.5);
    
    (a_matrix, precomputed_least_squares_result)
}

pub fn compute_least_squares_solution
(
    a_matrix: &OMatrix<f64, U4, U3>,
    precomputed_least_squares_result: &OMatrix<f64, U3, U4>,
    mic_distances: &Vector4<f64>
) -> (OMatrix<f64, U3, U1>, OMatrix<f64, U3, U1>)
{
    let c_vec = Vector4::from_row_slice(&[
        a_matrix.m11.powi(2) + a_matrix.m12.powi(2) + a_matrix.m13.powi(2) - mic_distances[0].powi(2),
        a_matrix.m21.powi(2) + a_matrix.m22.powi(2) + a_matrix.m23.powi(2) - mic_distances[1].powi(2),
        a_matrix.m31.powi(2) + a_matrix.m32.powi(2) + a_matrix.m33.powi(2) - mic_distances[2].powi(2),
        a_matrix.m41.powi(2) + a_matrix.m42.powi(2) + a_matrix.m43.powi(2) - mic_distances[3].powi(2)
    ]);

    let constants = precomputed_least_squares_result * c_vec;
    let coefficients = precomputed_least_squares_result * mic_distances.scale(-2.0);

    (constants, coefficients)
}

