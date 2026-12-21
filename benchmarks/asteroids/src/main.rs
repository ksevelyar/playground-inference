use bevy::prelude::*;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                fit_canvas_to_parent: true,
                ..default()
            }),
            ..default()
        }))
        .add_systems(Startup, setup)
        .run();
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let mut triangle = Mesh::from(Triangle2d::new(
        Vec2::new(0.0, 180.0),
        Vec2::new(-180.0, -140.0),
        Vec2::new(180.0, -140.0),
    ));
    triangle.insert_attribute(
        Mesh::ATTRIBUTE_COLOR,
        vec![
            LinearRgba::RED.to_f32_array(),
            LinearRgba::GREEN.to_f32_array(),
            LinearRgba::BLUE.to_f32_array(),
        ],
    );

    commands.spawn(Camera2d);
    commands.spawn((
        Mesh2d(meshes.add(triangle)),
        MeshMaterial2d(materials.add(ColorMaterial::default())),
    ));
}
