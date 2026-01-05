use bevy::prelude::*;
use bevy::input::mouse::MouseMotion;
use bevy::window::{CursorGrabMode, PrimaryWindow};
use bevy::ecs::message::MessageReader;

#[derive(Component)]
pub struct CameraController {
    pub speed: f32,
    pub sensitivity: f32,
    pub yaw: f32,
    pub pitch: f32,
}

impl Default for CameraController {
    fn default() -> Self {
        Self {
            speed: 5.0,
            sensitivity: 0.002,
            yaw: 0.0,
            pitch: 0.0,
        }
    }
}

pub fn camera_controller_system(
    time: Res<Time>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mut mouse_motion_events: MessageReader<MouseMotion>,
    mouse_button: Res<ButtonInput<MouseButton>>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
    mut query: Query<(&mut Transform, &mut CameraController)>,
) {
    let delta = time.delta_secs();

    for (mut transform, mut controller) in query.iter_mut() {
        // 마우스 우클릭으로 카메라 회전 활성화
        if let Ok(mut window) = windows.single_mut() {
            if mouse_button.pressed(MouseButton::Right) {

                // 마우스 움직임 처리
                for motion in mouse_motion_events.read() {
                    controller.yaw -= motion.delta.x * controller.sensitivity;
                    controller.pitch -= motion.delta.y * controller.sensitivity;
                    controller.pitch = controller.pitch.clamp(-1.54, 1.54); // 거의 90도 제한
                }

                // 카메라 회전 적용
                transform.rotation = Quat::from_euler(
                    EulerRot::YXZ,
                    controller.yaw,
                    controller.pitch,
                    0.0,
                );
            }
        }

        // WASD 이동
        let mut direction = Vec3::ZERO;

        if keyboard.pressed(KeyCode::KeyW) {
            direction -= *transform.local_z(); // forward
        }
        if keyboard.pressed(KeyCode::KeyS) {
            direction += *transform.local_z(); // backward
        }
        if keyboard.pressed(KeyCode::KeyA) {
            direction -= *transform.local_x(); // left
        }
        if keyboard.pressed(KeyCode::KeyD) {
            direction += *transform.local_x(); // right
        }

        // 상하 이동 (Space, Shift)
        if keyboard.pressed(KeyCode::Space) {
            direction += Vec3::Y;
        }
        if keyboard.pressed(KeyCode::ShiftLeft) || keyboard.pressed(KeyCode::ShiftRight) {
            direction -= Vec3::Y;
        }

        // 속도 부스트 (Ctrl)
        let speed_multiplier = if keyboard.pressed(KeyCode::ControlLeft) || keyboard.pressed(KeyCode::ControlRight) {
            3.0
        } else {
            1.0
        };

        if direction.length() > 0.0 {
            direction = direction.normalize();
            transform.translation += direction * controller.speed * speed_multiplier * delta;
        }
    }
}

pub fn setup_camera_controller(
    mut commands: Commands,
    camera_query: Query<Entity, With<Camera3d>>,
) {
    for entity in camera_query.iter() {
        commands.entity(entity).insert(CameraController::default());
    }
}