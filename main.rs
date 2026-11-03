// Erik Thompson, CS116A, Professor Smith
// Assignment 2 - Main Program
// The code below builds the five images 
// Each image uses four spheres, a ground plane, and two point lights.
// -------------------------------------------------------------
use glam::{Quat, Vec3};
use ray_tracer::render::render_scene;
use ray_tracer::{Camera, Film, Material, Plane, PointLight, Scene, Sphere, Transform};

const WIDTH: u32 = 1024;
const HEIGHT: u32 = 768;

fn make_scene(mode: usize) -> Scene {
    // Change the lighting and materials for each  image.
    let background = match mode {
        1 => Vec3::new(0.015, 0.02, 0.045),
        2 => Vec3::new(0.055, 0.035, 0.02),
        3 => Vec3::new(0.02, 0.025, 0.03),
        _ => Vec3::new(0.025, 0.03, 0.04),
    };
    let mut scene = Scene::new(background);
    let floor_material = Material::new(Vec3::new(0.32, 0.34, 0.38), Vec3::splat(0.15), 24.0);
    scene.add_shape(Plane::new(Transform::identity(), floor_material));

    // Colors used by the images that contain different colored spheres.
    let colors = [
        Vec3::new(0.90, 0.12, 0.08),
        Vec3::new(0.08, 0.42, 0.95),
        Vec3::new(0.10, 0.78, 0.36),
        Vec3::new(0.95, 0.55, 0.08),
    ];
    // The fifth image keeps the color constant and varies shininess.
    let shininess = if mode == 4 {
        [4.0, 16.0, 64.0, 256.0]
    } else {
        [48.0; 4]
    };
    let same_color = Vec3::new(0.26, 0.62, 0.95);
    // Give every sphere a different position and size.
    // The y position equals the radius so that each sphere rests on the plane.
    let positions = [
        Vec3::new(-3.00, 0.85, -4.3),
        Vec3::new(-1.00, 1.25, -5.0),
        Vec3::new(1.10, 0.70, -4.0),
        Vec3::new(3.20, 1.05, -4.7),
    ];
    let radii = [0.85, 1.25, 0.70, 1.05];

    for i in 0..4 {
        let color = if mode == 4 { same_color } else { colors[i] };
        let material = Material::new(
            color,
            // Mode 3 demonstrates Lambert shading by removing specular light.
            if mode == 3 {
                Vec3::ZERO
            } else {
                Vec3::splat(if mode == 2 { 0.18 } else { 0.5 })
            },
            shininess[i],
        );
        let transform = Transform::new(positions[i], Quat::IDENTITY, Vec3::splat(radii[i]));
        scene.add_shape(Sphere::with_material(transform, material));
    }

    // Every scene has two point lights, but their positions and colors vary.
    match mode {
        1 => {
            scene.add_light(PointLight::new(
                Vec3::new(-4.0, 7.0, 3.0),
                Vec3::new(1.0, 0.78, 0.62),
                1.25,
            ));
            scene.add_light(PointLight::new(
                Vec3::new(5.0, 3.0, -1.0),
                Vec3::new(0.45, 0.60, 1.0),
                0.75,
            ));
        }
        2 => {
            scene.add_light(PointLight::new(
                Vec3::new(0.0, 8.0, 1.0),
                Vec3::new(1.0, 0.95, 0.82),
                1.35,
            ));
            scene.add_light(PointLight::new(
                Vec3::new(-5.0, 2.0, -3.0),
                Vec3::new(0.55, 0.65, 1.0),
                0.35,
            ));
        }
        3 => {
            scene.add_light(PointLight::new(
                Vec3::new(-4.0, 6.0, 2.0),
                Vec3::ONE,
                1.1,
            ));
            scene.add_light(PointLight::new(
                Vec3::new(4.0, 4.0, 0.0),
                Vec3::new(0.75, 0.85, 1.0),
                0.55,
            ));
        }
        _ => {
            scene.add_light(PointLight::new(Vec3::new(-4.0, 6.0, 2.0), Vec3::ONE, 1.1));
            scene.add_light(PointLight::new(
                Vec3::new(4.0, 4.0, 0.0),
                Vec3::new(0.75, 0.85, 1.0),
                0.55,
            ));
        }
    }
    scene
}

fn main() -> Result<(), ray_tracer::FilmError> {
    let camera = Camera::new(
        Vec3::new(0.0, 3.4, 6.8),
        Vec3::new(0.0, 1.0, -4.5),
        Vec3::Y,
        48.0,
        WIDTH as f32 / HEIGHT as f32,
    );
    // Produce three Blinn-Phong images, one Lambert image, and one
    // same-color shininess comparison image.
    for mode in 0..5 {
        let scene = make_scene(mode);
        let mut film = Film::with_background(WIDTH, HEIGHT, scene.background);
        render_scene(&camera, &mut film, &scene);
        film.save_png(format!("render_{}.png", mode + 1))?;
    }
    Ok(())
}
