use std::collections::HashSet;

use bevy_math::{DVec3, Vec3};
use navpoint_simulation::muzzle_contract_v0::{
    CardinalRotation, GeometryError, MountFrame, MuzzlePose, NodeRole, NodeTrs, OwnerPose,
    evaluate_muzzle,
};

type Mat = [[i32; 3]; 3];
type FMat = [[f64; 3]; 3];

const IDENTITY: Mat = [[1, 0, 0], [0, 1, 0], [0, 0, 1]];
const PERMUTATIONS: [[usize; 3]; 6] = [
    [0, 1, 2],
    [0, 2, 1],
    [1, 0, 2],
    [1, 2, 0],
    [2, 0, 1],
    [2, 1, 0],
];

fn column_vector(matrix: Mat, column: usize) -> Vec3 {
    Vec3::new(
        matrix[0][column] as f32,
        matrix[1][column] as f32,
        matrix[2][column] as f32,
    )
}

fn rotation_from_matrix(matrix: Mat) -> CardinalRotation {
    CardinalRotation {
        right: column_vector(matrix, 0),
        up: column_vector(matrix, 1),
        back: column_vector(matrix, 2),
    }
}

fn identity_rotation() -> CardinalRotation {
    rotation_from_matrix(IDENTITY)
}

fn valid_owner() -> OwnerPose {
    OwnerPose {
        position: Vec3::ZERO,
        rotation: identity_rotation(),
    }
}

fn valid_mount() -> MountFrame {
    MountFrame {
        position: Vec3::ZERO,
        rotation: identity_rotation(),
    }
}

fn valid_node(role: NodeRole) -> NodeTrs {
    NodeTrs {
        role,
        translation: Vec3::ZERO,
        rotation: identity_rotation(),
        scale: Vec3::ONE,
    }
}

fn determinant(matrix: Mat) -> i32 {
    matrix[0][0] * (matrix[1][1] * matrix[2][2] - matrix[1][2] * matrix[2][1])
        - matrix[0][1] * (matrix[1][0] * matrix[2][2] - matrix[1][2] * matrix[2][0])
        + matrix[0][2] * (matrix[1][0] * matrix[2][1] - matrix[1][1] * matrix[2][0])
}

fn multiply(left: Mat, right: Mat) -> Mat {
    let mut result = [[0; 3]; 3];
    for (row_index, row) in result.iter_mut().enumerate() {
        for (column_index, entry) in row.iter_mut().enumerate() {
            *entry = left[row_index][0] * right[0][column_index]
                + left[row_index][1] * right[1][column_index]
                + left[row_index][2] * right[2][column_index];
        }
    }
    result
}

fn signed_permutations() -> Vec<Mat> {
    let mut matrices = Vec::new();
    for permutation in PERMUTATIONS {
        for signs in 0..8 {
            let mut matrix = [[0; 3]; 3];
            for (column, row) in permutation.iter().enumerate() {
                matrix[*row][column] = if signs & (1 << column) == 0 { 1 } else { -1 };
            }
            matrices.push(matrix);
        }
    }
    matrices
}

fn cardinal_matrices() -> Vec<Mat> {
    signed_permutations()
        .into_iter()
        .filter(|matrix| determinant(*matrix) == 1)
        .collect()
}

fn f64_vector(vector: Vec3) -> [f64; 3] {
    [
        f64::from(vector.x),
        f64::from(vector.y),
        f64::from(vector.z),
    ]
}

fn f64_matrix(rotation: CardinalRotation) -> FMat {
    let right = f64_vector(rotation.right);
    let up = f64_vector(rotation.up);
    let back = f64_vector(rotation.back);
    [
        [right[0], up[0], back[0]],
        [right[1], up[1], back[1]],
        [right[2], up[2], back[2]],
    ]
}

fn identity_f64() -> FMat {
    [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]
}

fn multiply_f64(left: FMat, right: FMat) -> FMat {
    let mut result = [[0.0; 3]; 3];
    for (row_index, row) in result.iter_mut().enumerate() {
        for (column_index, entry) in row.iter_mut().enumerate() {
            *entry = left[row_index][0] * right[0][column_index]
                + left[row_index][1] * right[1][column_index]
                + left[row_index][2] * right[2][column_index];
        }
    }
    result
}

fn multiply_vector_f64(matrix: FMat, vector: [f64; 3]) -> [f64; 3] {
    [
        matrix[0][0] * vector[0] + matrix[0][1] * vector[1] + matrix[0][2] * vector[2],
        matrix[1][0] * vector[0] + matrix[1][1] * vector[1] + matrix[1][2] * vector[2],
        matrix[2][0] * vector[0] + matrix[2][1] * vector[1] + matrix[2][2] * vector[2],
    ]
}

fn add_f64(left: [f64; 3], right: [f64; 3]) -> [f64; 3] {
    [left[0] + right[0], left[1] + right[1], left[2] + right[2]]
}

/// Independent f64 matrix oracle: it deliberately calls no production helper.
fn oracle_evaluate(
    owner: &OwnerPose,
    mount: &MountFrame,
    nodes: &[NodeTrs],
) -> ([f64; 3], [f64; 3]) {
    let owner_position = f64_vector(owner.position);
    let mount_position = f64_vector(mount.position);
    let owner_rotation = f64_matrix(owner.rotation);
    let mount_rotation = f64_matrix(mount.rotation);
    let mut translation = [0.0; 3];
    let mut rotation = identity_f64();

    for node in nodes {
        let node_translation = f64_vector(node.translation);
        let node_rotation = f64_matrix(node.rotation);
        translation = add_f64(translation, multiply_vector_f64(rotation, node_translation));
        rotation = multiply_f64(rotation, node_rotation);
    }

    let ship_rotation = multiply_f64(mount_rotation, rotation);
    let ship_position = add_f64(
        mount_position,
        multiply_vector_f64(mount_rotation, translation),
    );
    let world_position = add_f64(
        owner_position,
        multiply_vector_f64(owner_rotation, ship_position),
    );
    let world_rotation = multiply_f64(owner_rotation, ship_rotation);
    let direction = multiply_vector_f64(world_rotation, [0.0, 0.0, -1.0]);
    (world_position, direction)
}

fn assert_pose(actual: &MuzzlePose, position: [f64; 3], direction: [f64; 3]) {
    assert_eq!(actual.position.x, position[0]);
    assert_eq!(actual.position.y, position[1]);
    assert_eq!(actual.position.z, position[2]);
    assert_eq!(actual.direction.x, direction[0]);
    assert_eq!(actual.direction.y, direction[1]);
    assert_eq!(actual.direction.z, direction[2]);
}

fn assert_dvec3_finite(vector: DVec3) {
    assert!(vector.x.is_finite());
    assert!(vector.y.is_finite());
    assert!(vector.z.is_finite());
}

#[test]
fn all_24_rotations_and_basis_mapping_match_integer_oracle() {
    let all_signed_permutations = signed_permutations();
    assert_eq!(all_signed_permutations.len(), 48);
    let matrices = cardinal_matrices();
    assert_eq!(matrices.len(), 24);
    assert_eq!(matrices.iter().collect::<HashSet<_>>().len(), 24);

    for matrix in all_signed_permutations {
        let constructed = CardinalRotation::from_axes(
            column_vector(matrix, 0),
            column_vector(matrix, 1),
            column_vector(matrix, 2),
        );
        assert_eq!(constructed.is_ok(), determinant(matrix) == 1);
        if determinant(matrix) != 1 {
            continue;
        }

        let rotation = rotation_from_matrix(matrix);
        assert_eq!(constructed, Ok(rotation));
        assert_eq!(rotation.right, column_vector(matrix, 0));
        assert_eq!(rotation.up, column_vector(matrix, 1));
        assert_eq!(rotation.back, column_vector(matrix, 2));
        for (basis, column) in [(Vec3::X, 0), (Vec3::Y, 1), (Vec3::Z, 2)] {
            assert_eq!(rotation.rotate(basis), column_vector(matrix, column));
        }
        assert_eq!(
            CardinalRotation::from_forward_up(-column_vector(matrix, 2), column_vector(matrix, 1)),
            Ok(rotation)
        );
    }
}

#[test]
fn fixed_forward_up_is_exact_identity() {
    let fixed = CardinalRotation::from_forward_up(Vec3::NEG_Z, Vec3::Y).unwrap();
    assert_eq!(fixed, CardinalRotation::identity());
    assert_eq!(fixed.right, Vec3::X);
    assert_eq!(fixed.up, Vec3::Y);
    assert_eq!(fixed.back, Vec3::Z);
}

#[test]
fn all_576_composition_pairs_match_independent_matrix_multiplication() {
    let matrices = cardinal_matrices();
    let mut pairs = 0;
    for left in &matrices {
        for right in &matrices {
            let expected = multiply(*left, *right);
            assert_eq!(determinant(expected), 1);
            let actual = rotation_from_matrix(*left).compose(rotation_from_matrix(*right));
            assert_eq!(
                actual,
                rotation_from_matrix(expected),
                "wrong composition for {left:?} and {right:?}"
            );
            pairs += 1;
        }
    }
    assert_eq!(pairs, 576);
}

#[test]
fn direct_chain_matches_hand_calculation_and_f64_oracle() {
    let owner_matrix = [[1, 0, 0], [0, 0, 1], [0, -1, 0]];
    let mount_matrix = [[0, 1, 0], [-1, 0, 0], [0, 0, 1]];
    let muzzle_matrix = [[0, 0, 1], [0, 1, 0], [-1, 0, 0]];
    let owner = OwnerPose {
        position: Vec3::new(10.0, 20.0, 30.0),
        rotation: rotation_from_matrix(owner_matrix),
    };
    let mount = MountFrame {
        position: Vec3::new(1.0, 2.0, 3.0),
        rotation: rotation_from_matrix(mount_matrix),
    };
    let nodes = [NodeTrs {
        role: NodeRole::Muzzle,
        translation: Vec3::new(4.0, 5.0, 6.0),
        rotation: rotation_from_matrix(muzzle_matrix),
        scale: Vec3::ONE,
    }];

    let (oracle_position, oracle_direction) = oracle_evaluate(&owner, &mount, &nodes);
    assert_eq!(oracle_position, [16.0, 29.0, 32.0]);
    assert_eq!(oracle_direction, [0.0, 0.0, -1.0]);
    let pose = evaluate_muzzle(&owner, &mount, &nodes).unwrap();
    assert_pose(&pose, [16.0, 29.0, 32.0], [0.0, 0.0, -1.0]);
    assert_pose(&pose, oracle_position, oracle_direction);
    assert_dvec3_finite(pose.position);
    assert_dvec3_finite(pose.direction);
}

#[test]
fn review_non_commuting_owner_mount_yaw_pitch_muzzle_chain_ends_at_y_and_minus_y() {
    // Independent proper-cardinal matrices, stored row-major. Adjacent pairs
    // deliberately do not commute; all five rotations are distinct.
    let matrices = [
        [[1, 0, 0], [0, 0, 1], [0, -1, 0]],
        [[0, 1, 0], [-1, 0, 0], [0, 0, 1]],
        [[1, 0, 0], [0, 0, -1], [0, 1, 0]],
        [[0, -1, 0], [1, 0, 0], [0, 0, 1]],
        [[0, 0, 1], [0, 1, 0], [-1, 0, 0]],
    ];
    for pair in matrices.windows(2) {
        assert_ne!(multiply(pair[0], pair[1]), multiply(pair[1], pair[0]));
    }

    let owner = OwnerPose {
        position: Vec3::new(1.0, 2.0, 3.0),
        rotation: rotation_from_matrix(matrices[0]),
    };
    let mount = MountFrame {
        position: Vec3::new(4.0, 5.0, 6.0),
        rotation: rotation_from_matrix(matrices[1]),
    };
    let nodes = [
        NodeTrs {
            role: NodeRole::Yaw,
            translation: Vec3::new(1.0, -2.0, 1.0),
            rotation: rotation_from_matrix(matrices[2]),
            scale: Vec3::ONE,
        },
        NodeTrs {
            role: NodeRole::Pitch,
            translation: Vec3::new(2.0, 1.0, -1.0),
            rotation: rotation_from_matrix(matrices[3]),
            scale: Vec3::ONE,
        },
        NodeTrs {
            role: NodeRole::Muzzle,
            translation: Vec3::new(-9.0, 1.0, 4.0),
            rotation: rotation_from_matrix(matrices[4]),
            scale: Vec3::ONE,
        },
    ];

    let (oracle_position, oracle_direction) = oracle_evaluate(&owner, &mount, &nodes);
    assert_eq!(oracle_position, [0.0, 1.0, 0.0]);
    assert_eq!(oracle_direction, [0.0, -1.0, 0.0]);
    let pose = evaluate_muzzle(&owner, &mount, &nodes).unwrap();
    assert_pose(&pose, [0.0, 1.0, 0.0], [0.0, -1.0, 0.0]);
    assert_pose(&pose, oracle_position, oracle_direction);
}

#[test]
fn f32_inputs_are_cast_to_f64_before_accumulation() {
    let owner = OwnerPose {
        position: Vec3::new(16_777_216.0, 0.1, -0.1),
        rotation: identity_rotation(),
    };
    let mount = valid_mount();
    let nodes = [NodeTrs {
        role: NodeRole::Muzzle,
        translation: Vec3::new(1.0, 0.0, 0.0),
        rotation: identity_rotation(),
        scale: Vec3::ONE,
    }];
    let expected_position = [16_777_217.0, f64::from(0.1_f32), f64::from(-0.1_f32)];
    let (oracle_position, oracle_direction) = oracle_evaluate(&owner, &mount, &nodes);
    assert_eq!(oracle_position, expected_position);
    assert_eq!(oracle_direction, [0.0, 0.0, -1.0]);

    let pose = evaluate_muzzle(&owner, &mount, &nodes).unwrap();
    assert_pose(&pose, expected_position, [0.0, 0.0, -1.0]);
}

#[test]
fn every_cardinal_owner_rotation_preserves_the_exact_minus_back_direction() {
    for matrix in cardinal_matrices() {
        let owner = OwnerPose {
            position: Vec3::ZERO,
            rotation: rotation_from_matrix(matrix),
        };
        let mount = valid_mount();
        let nodes = [valid_node(NodeRole::Muzzle)];
        let back = f64_vector(column_vector(matrix, 2));
        let pose = evaluate_muzzle(&owner, &mount, &nodes).unwrap();
        assert_pose(&pose, [0.0; 3], [-back[0], -back[1], -back[2]]);
    }
}

#[test]
fn root_and_mount_roles_have_their_specific_error() {
    let owner = valid_owner();
    let mount = valid_mount();
    let root = [valid_node(NodeRole::Root)];
    assert_eq!(
        evaluate_muzzle(&owner, &mount, &root),
        Err(GeometryError::RootOrMountNodeNotAllowed)
    );

    let repeated_mount = [
        valid_node(NodeRole::Yaw),
        valid_node(NodeRole::Mount),
        valid_node(NodeRole::Muzzle),
    ];
    assert_eq!(
        evaluate_muzzle(&owner, &mount, &repeated_mount),
        Err(GeometryError::RootOrMountNodeNotAllowed)
    );
}

#[test]
fn empty_two_and_more_than_three_node_chains_have_length_error() {
    let owner = valid_owner();
    let mount = valid_mount();
    let empty: [NodeTrs; 0] = [];
    assert_eq!(
        evaluate_muzzle(&owner, &mount, &empty),
        Err(GeometryError::InvalidChainLength)
    );

    let two = [valid_node(NodeRole::Yaw), valid_node(NodeRole::Muzzle)];
    assert_eq!(
        evaluate_muzzle(&owner, &mount, &two),
        Err(GeometryError::InvalidChainLength)
    );

    let four = [
        valid_node(NodeRole::Yaw),
        valid_node(NodeRole::Pitch),
        valid_node(NodeRole::Muzzle),
        valid_node(NodeRole::Muzzle),
    ];
    assert_eq!(
        evaluate_muzzle(&owner, &mount, &four),
        Err(GeometryError::InvalidChainLength)
    );
}

#[test]
fn wrong_role_sequences_have_sequence_error() {
    let owner = valid_owner();
    let mount = valid_mount();
    let one = [valid_node(NodeRole::Yaw)];
    assert_eq!(
        evaluate_muzzle(&owner, &mount, &one),
        Err(GeometryError::InvalidNodeSequence)
    );

    let three = [
        valid_node(NodeRole::Yaw),
        valid_node(NodeRole::Muzzle),
        valid_node(NodeRole::Pitch),
    ];
    assert_eq!(
        evaluate_muzzle(&owner, &mount, &three),
        Err(GeometryError::InvalidNodeSequence)
    );
}

#[test]
fn non_unit_scale_has_scale_error() {
    let owner = valid_owner();
    let mount = valid_mount();
    let mut node = valid_node(NodeRole::Muzzle);
    node.scale = Vec3::new(1.0, 2.0, 1.0);
    let nodes = [node];
    assert_eq!(
        evaluate_muzzle(&owner, &mount, &nodes),
        Err(GeometryError::InvalidScale)
    );
}

#[test]
fn nan_and_infinite_positions_and_translations_have_input_error() {
    let bad_values = [
        Vec3::splat(f32::NAN),
        Vec3::splat(f32::INFINITY),
        Vec3::splat(f32::NEG_INFINITY),
    ];
    for bad in bad_values {
        let mut owner = valid_owner();
        owner.position = bad;
        assert_eq!(
            evaluate_muzzle(&owner, &valid_mount(), &[valid_node(NodeRole::Muzzle)]),
            Err(GeometryError::NonFiniteInput)
        );

        let mut mount = valid_mount();
        mount.position = bad;
        assert_eq!(
            evaluate_muzzle(&valid_owner(), &mount, &[valid_node(NodeRole::Muzzle)]),
            Err(GeometryError::NonFiniteInput)
        );

        let mut node = valid_node(NodeRole::Muzzle);
        node.translation = bad;
        assert_eq!(
            evaluate_muzzle(&valid_owner(), &valid_mount(), &[node]),
            Err(GeometryError::NonFiniteInput)
        );
    }
}

#[test]
fn invalid_rotations_are_rejected_by_constructors_and_evaluation() {
    let invalid = CardinalRotation {
        right: Vec3::X,
        up: Vec3::X,
        back: Vec3::Z,
    };
    assert_eq!(
        CardinalRotation::from_axes(Vec3::X, Vec3::X, Vec3::Z),
        Err(GeometryError::InvalidRotation)
    );
    assert_eq!(
        CardinalRotation::from_axes(Vec3::X, Vec3::Y, Vec3::NEG_Z),
        Err(GeometryError::InvalidRotation)
    );
    assert_eq!(
        CardinalRotation::from_forward_up(Vec3::NEG_Z, Vec3::NEG_Z),
        Err(GeometryError::InvalidRotation)
    );
    assert_eq!(
        CardinalRotation::from_forward_up(Vec3::new(1.0, 1.0, 0.0), Vec3::Y),
        Err(GeometryError::InvalidRotation)
    );

    let mut owner = valid_owner();
    owner.rotation = invalid;
    assert_eq!(
        evaluate_muzzle(&owner, &valid_mount(), &[valid_node(NodeRole::Muzzle)]),
        Err(GeometryError::InvalidRotation)
    );

    let mut mount = valid_mount();
    mount.rotation = invalid;
    assert_eq!(
        evaluate_muzzle(&valid_owner(), &mount, &[valid_node(NodeRole::Muzzle)]),
        Err(GeometryError::InvalidRotation)
    );

    let mut node = valid_node(NodeRole::Muzzle);
    node.rotation = invalid;
    assert_eq!(
        evaluate_muzzle(&valid_owner(), &valid_mount(), &[node]),
        Err(GeometryError::InvalidRotation)
    );
}

#[test]
fn multiple_simultaneous_violations_are_only_required_to_fail() {
    let invalid = CardinalRotation {
        right: Vec3::X,
        up: Vec3::X,
        back: Vec3::Z,
    };
    let mut root = valid_node(NodeRole::Root);
    root.translation = Vec3::splat(f32::NAN);
    root.rotation = invalid;
    root.scale = Vec3::ZERO;
    assert!(evaluate_muzzle(&valid_owner(), &valid_mount(), &[root]).is_err());

    let mut first = valid_node(NodeRole::Yaw);
    first.scale = Vec3::ZERO;
    let mut second = valid_node(NodeRole::Muzzle);
    second.translation = Vec3::splat(f32::INFINITY);
    assert!(evaluate_muzzle(&valid_owner(), &valid_mount(), &[first, second]).is_err());
}
