use bevy::prelude::*;
use std::collections::VecDeque;

const FADE_DURATION: f32 = 2.0; // 완전히 사라지는 시간 (초) - 원하는 대로 조정 가능

#[derive(Clone, Copy)]
pub struct FeaturePoint {
    pub x: f32, // centroid
    pub y: f32, // roughness
    pub z: f32, // flux
}

pub fn point_normalize(centroid: f32, roughness: f32, flux: f32, sample_rate: f32) -> FeaturePoint {
    FeaturePoint {
        x: centroid / (sample_rate / 4.0),  // 3.0 ~ 6.0        (default: 4.0
        y: roughness * 20.0,                // roughness 증폭     (default: 10.0
        z: flux / 50.0,                     // flux 정규화     (default: 50.0
    }
}

#[derive(Component)]
pub struct AudioDot {
    created_at: f32, // 생성 시간
}

#[derive(Component)]
pub struct AudioLine {
    created_at: f32, // 생성 시간
}

#[derive(Resource)]
pub struct AudioTime {
    elapsed: f32,
}

#[derive(Resource)]
pub struct TrailHistory {
    positions: VecDeque<(Vec3, f32)>, // (위치, 생성시간)
}

pub fn setup_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // ===== Camera =====
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(6.0, 6.0, 10.0)
            .looking_at(Vec3::new(4.0, 2.0, 0.0), Vec3::Y),
    ));

    // ===== Light =====
    commands.spawn((
        PointLight {
            intensity: 3_000_000.0,
            shadows_enabled: true,
            ..default()
        },
        Transform::from_xyz(4.0, 6.0, 4.0),
    ));

    // ===== Resources 초기화 =====
    commands.insert_resource(AudioTime { elapsed: 0.0 });
    commands.insert_resource(TrailHistory {
        positions: VecDeque::new(),
    });
}

pub fn update_scene(
    receiver: Res<crate::FeatureReceiver>,
    mut time_res: ResMut<AudioTime>,
    mut trail_history: ResMut<TrailHistory>,
    time: Res<Time>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut dot_query: Query<(Entity, &AudioDot, &MeshMaterial3d<StandardMaterial>)>,
    mut line_query: Query<(Entity, &AudioLine, &MeshMaterial3d<StandardMaterial>)>,
) {
    // 시간 업데이트
    time_res.elapsed += time.delta_secs();
    let current_time = time_res.elapsed;

    // 오래된 점과 선 제거 및 페이드 아웃
    for (entity, dot, material_handle) in dot_query.iter_mut() {
        let age = current_time - dot.created_at;
        if age > FADE_DURATION {
            commands.entity(entity).despawn();
        } else {
            // 페이드 아웃 효과
            if let Some(material) = materials.get_mut(material_handle.id()) {
                let alpha = 1.0 - (age / FADE_DURATION);
                material.base_color = Color::srgba(0.2, 0.8, 1.0, alpha);
                let emissive_strength = alpha * 1.5;
                material.emissive = LinearRgba::new(
                    0.5 * emissive_strength,
                    1.0 * emissive_strength,
                    1.5 * emissive_strength,
                    1.0
                );
            }
        }
    }

    for (entity, line, material_handle) in line_query.iter_mut() {
        let age = current_time - line.created_at;
        if age > FADE_DURATION {
            commands.entity(entity).despawn();
        } else {
            // 페이드 아웃 효과
            if let Some(material) = materials.get_mut(material_handle.id()) {
                let alpha = 1.0 - (age / FADE_DURATION);
                material.base_color = Color::srgba(0.5, 1.0, 0.8, alpha * 0.5);
                let emissive_strength = alpha * 0.8;
                material.emissive = LinearRgba::new(
                    0.3 * emissive_strength,
                    0.8 * emissive_strength,
                    0.5 * emissive_strength,
                    1.0
                );
            }
        }
    }

    // 새로운 오디오 데이터 처리
    while let Ok(point) = receiver.0.try_recv() {
        let new_position = Vec3::new(
            point.x * 8.0,
            point.y.clamp(0.0, 5.0),
            point.z * 4.0,
        );

        // 새 점 생성
        let sphere_mesh = meshes.add(Sphere::new(0.08).mesh().ico(5).unwrap());
        let dot_material = materials.add(StandardMaterial {
            base_color: Color::srgb(0.2, 0.8, 1.0),
            emissive: LinearRgba::new(0.5, 1.0, 1.5, 1.0),
            ..default()
        });

        commands.spawn((
            AudioDot {
                created_at: current_time,
            },
            Mesh3d(sphere_mesh),
            MeshMaterial3d(dot_material),
            Transform::from_translation(new_position),
        ));

        // 이전 점과 선으로 연결
        if let Some((prev_pos, _)) = trail_history.positions.back() {
            let midpoint = (*prev_pos + new_position) / 2.0;
            let direction = new_position - *prev_pos;
            let length = direction.length();

            let cylinder = Cylinder::new(0.01, length);
            let line_mesh = meshes.add(cylinder.mesh().resolution(8).build());

            let line_material = materials.add(StandardMaterial {
                base_color: Color::srgb(0.5, 1.0, 0.8),
                emissive: LinearRgba::new(0.3, 0.8, 0.5, 1.0),
                unlit: true,
                ..default()
            });

            // Y축(실린더 기본 방향)을 direction 방향으로 회전
            let rotation = Quat::from_rotation_arc(Vec3::Y, direction.normalize());

            commands.spawn((
                AudioLine {
                    created_at: current_time,
                },
                Mesh3d(line_mesh),
                MeshMaterial3d(line_material),
                Transform::from_translation(midpoint).with_rotation(rotation),
            ));
        }

        // 히스토리에 추가
        trail_history.positions.push_back((new_position, current_time));

        // 오래된 히스토리 제거
        while let Some((_, created_at)) = trail_history.positions.front() {
            if current_time - created_at > FADE_DURATION {
                trail_history.positions.pop_front();
            } else {
                break;
            }
        }
    }
}