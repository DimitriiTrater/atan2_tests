fn main() {}

#[cfg(test)]
mod tests {
    use std::f32::{self, consts::PI};

    #[test]
    fn test_atan2_sign_behavior() {
        let pos_zero = 0.0f32;
        let neg_zero = -0.0f32;

        // x >= +0, y >= +0: [+0, +pi/2]
        assert_eq!(f32::atan2(pos_zero, pos_zero), 0.0); // min
        assert_eq!(f32::atan2(pos_zero, 1.0), 0.0);
        assert_eq!(f32::atan2(1.0, pos_zero), PI / 2.0); // max

        // x >= +0, y <= -0: [-pi/2, -0]
        assert_eq!(f32::atan2(neg_zero, pos_zero), -0.0);
        assert_eq!(f32::atan2(neg_zero, 1.0), -0.0);
        assert_eq!(f32::atan2(-1.0, pos_zero), -PI / 2.0);

        // x <= -0, y >= +0: [pi/2, pi]
        assert_eq!(f32::atan2(pos_zero, neg_zero), PI);
        assert_eq!(f32::atan2(pos_zero, -1.0), PI);
        assert_eq!(f32::atan2(1.0, neg_zero), PI / 2.0);
        assert_eq!(f32::atan2(f32::INFINITY, -f32::INFINITY), 3.0 * PI / 4.0);

        // x <= -0, y <= -0: [-pi, -pi/2]
        assert_eq!(f32::atan2(neg_zero, neg_zero), -PI);
        assert_eq!(f32::atan2(neg_zero, -1.0), -PI);
        assert_eq!(f32::atan2(-1.0, neg_zero), -PI / 2.0);
        assert_eq!(f32::atan2(-f32::INFINITY, -f32::INFINITY), -3.0 * PI / 4.0);
    }

    #[test]
    fn test_atan2_special_cases() {
        let pos_zero = 0.0f32;
        let neg_zero = -0.0f32;

        assert_eq!(f32::atan2(pos_zero, pos_zero), 0.0);
        assert_eq!(f32::atan2(neg_zero, pos_zero), -0.0);
        assert_eq!(f32::atan2(pos_zero, neg_zero), PI);
        assert_eq!(f32::atan2(neg_zero, neg_zero), -PI);

        assert!(f32::atan2(neg_zero, pos_zero).is_sign_negative());
        assert!(f32::atan2(pos_zero, neg_zero).is_sign_positive());
    }

    #[test]
    fn test_atan2_quadrants() {
        let result1 = f32::atan2(1.0, 1.0);
        assert!(result1 > 0.0 && result1 < PI / 2.0);

        let result2 = f32::atan2(1.0, -1.0);
        assert!(result2 > PI / 2.0 && result2 < PI);

        let result3 = f32::atan2(-1.0, -1.0);
        assert!(result3 < -PI / 2.0 && result3 > -PI);

        let result4 = f32::atan2(-1.0, 1.0);
        assert!(result4 < 0.0 && result4 > -PI / 2.0);
    }

    #[test]
    fn test_atan2_common_values() {
        assert_eq!(f32::atan2(0.0, 1.0), 0.0);
        assert_eq!(f32::atan2(1.0, 0.0), PI / 2.0);
        assert_eq!(f32::atan2(0.0, -1.0), PI);
        assert_eq!(f32::atan2(-1.0, 0.0), -PI / 2.0);

        assert!((f32::atan2(1.0, 1.0) - PI / 4.0).abs() < 1e-6);
    }
}
