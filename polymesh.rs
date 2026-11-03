// Erik Thompson, CS116A, Professor Smith
// Assignment 3 - Indexed Mesh
// The code below shows my implementation of a polymesh
//
// -------------------------------------------------------------
// glam libraries
use glam::Vec3;
// use material, ray, and transform from other files
use crate::{material::Material, ray::Ray, shape::Transform};

#[derive(Debug)]
pub struct TriangleHit {
    pub t: f32,
    pub weights: [f32; 3],
}

// define the indexed triangle, track position and normal indices
pub struct IndexedTriangle {
    pub vertex_indices: [usize; 3],
    pub normal_indices: [usize; 3],
}

impl IndexedTriangle {
    // constructor, return self
    pub fn new(vertex_indices: [usize; 3], normal_indices: [usize; 3]) -> Self {
        Self {
            vertex_indices,
            normal_indices,
        }
    }

    // retrieves position of triangle
    pub fn verticies(&self, positions: &[Vec3]) -> [Vec3; 3]{
        [
        positions[self.vertex_indices[0]],
        positions[self.vertex_indices[1]],
        positions[self.vertex_indices[2]],
        ]
    }

    // retrieves triangle's three normals
    pub fn normals(&self, vertex_normals: &[Vec3]) -> [Vec3; 3] {
        [
        vertex_normals[self.normal_indices[0]],
        vertex_normals[self.normal_indices[1]],
        vertex_normals[self.normal_indices[2]],
        ]
    }

    // ray e + t d against triangle (a, b, c) -> (t, beta, gamma) of the hit
    // loop through triangles, calling hit, keep nearest valid hit, interpolate
    // triangle's normal
    pub fn hit(&self, ray: &Ray, positions: &[Vec3]) -> Option<TriangleHit> {
        // define positions
        let [a, b, c] = self.verticies(positions);
        // calculate edges
        let edge_ab = b - a;
        let edge_ac = c - a;
        // find normal and normal squared
        let normal = edge_ab.cross(edge_ac);
        let normal_squared = normal.length_squared();
        if !normal_squared.is_finite() || normal_squared <= 0.0 {
            return None;
        }

        let denominator = normal.dot(ray.direction());
        // Scale the parallel-ray tolerance by the normal and direction lengths.
        let parallel_tolerance = 1e-6 * normal_squared.sqrt() * ray.direction().length();
        if !denominator.is_finite() || denominator.abs() <= parallel_tolerance {
            return None;
        }

        let t = normal.dot(a - ray.origin()) / denominator;
        if !t.is_finite() || t < 0.0 {
            return None;
        }

        let offset = ray.eval_point(t) - a;
        let weight_b = offset.cross(edge_ac).dot(normal) / normal_squared;
        let weight_c = edge_ab.cross(offset).dot(normal) / normal_squared;
        let weight_a = 1.0 - weight_b - weight_c;
        let weights = [weight_a, weight_b, weight_c];
        if weights.iter().any(|weight| !weight.is_finite() || *weight < 0.0) {
            return None;
        }

        Some(TriangleHit { t, weights })
    }

}

pub struct Polymesh{
    // position coordinates
    pub verticies: Vec<Vec3>,
    // vertex normals
    pub normals: Vec<Vec3>,
    // triangle indicies
    pub triangles: Vec<IndexedTriangle>,
    pub transform: Transform,
    pub material: Material,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn triangle_hit_returns_distance_and_corner_weights() {
        let positions = [Vec3::ZERO, Vec3::X, Vec3::Y];
        let triangle = IndexedTriangle::new([0, 1, 2], [0, 0, 0]);
        for direction in [Vec3::Z, -Vec3::Z] {
            let ray = Ray::new(Vec3::new(0.25, 0.25, 0.0) - direction, direction);
            let hit = triangle.hit(&ray, &positions).unwrap();
            assert!((hit.t - 1.0).abs() < 1e-5);
            for (actual, expected) in hit.weights.into_iter().zip([0.5, 0.25, 0.25]) {
                assert!((actual - expected).abs() < 1e-5);
            }
        }
    }

    #[test]
    fn triangle_hit_accepts_edges_and_vertices() {
        let positions = [Vec3::ZERO, Vec3::X, Vec3::Y];
        let triangle = IndexedTriangle::new([0, 1, 2], [0, 0, 0]);
        for point in [Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::new(0.5, 0.5, 0.0)] {
            assert!(triangle.hit(&Ray::new(point + Vec3::Z, -Vec3::Z), &positions).is_some());
        }
    }

    #[test]
    fn triangle_hit_rejects_misses_parallel_rays_and_hits_behind_ray() {
        let positions = [Vec3::ZERO, Vec3::X, Vec3::Y];
        let triangle = IndexedTriangle::new([0, 1, 2], [0, 0, 0]);
        for ray in [
            Ray::new(Vec3::new(0.75, 0.75, 1.0), -Vec3::Z),
            Ray::new(Vec3::new(0.25, 0.25, 1.0), Vec3::X),
            Ray::new(Vec3::new(0.25, 0.25, 1.0), Vec3::Z),
        ] {
            assert!(triangle.hit(&ray, &positions).is_none());
        }
    }

    #[test]
    fn triangle_hit_rejects_degenerate_triangle() {
        let triangle = IndexedTriangle::new([0, 1, 2], [0, 0, 0]);
        let positions = [Vec3::ZERO, Vec3::X, 2.0 * Vec3::X];
        assert!(triangle.hit(&Ray::new(Vec3::Z, -Vec3::Z), &positions).is_none());
    }
}

impl Polymesh {
    pub fn new(verticies: Vec<Vec3>, normals: Vec<Vec3>, triangles: Vec<IndexedTriangle>, transform: Transform, material: Material) -> Self{
        Self {
            verticies,
            normals,
            triangles,
            transform,
            material,
        }
    }
}
