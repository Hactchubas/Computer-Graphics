use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Default, Serialize, Deserialize)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    pub const ZERO: Vec3 = Vec3 {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };

    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    pub fn add(self, o: Vec3) -> Vec3 {
        Vec3::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }
    pub fn sub(self, o: Vec3) -> Vec3 {
        Vec3::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }
    pub fn scale(self, k: f32) -> Vec3 {
        Vec3::new(self.x * k, self.y * k, self.z * k)
    }
    pub fn dot(self, o: Vec3) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    pub fn length(self) -> f32 {
        self.dot(self).sqrt()
    }
    pub fn normalize(self) -> Vec3 {
        let l = self.length();
        if l > 1e-8 {
            self.scale(1.0 / l)
        } else {
            Vec3::ZERO
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct Ball {
    pub id: u32,
    pub pos: Vec3,
    pub vel: Vec3,
    pub radius: f32,
    pub held_by: Option<String>,
    #[serde(skip)]
    pub spawn: Vec3,
}

impl Ball {
    fn is_static(&self) -> bool {
        if self.vel.x == 0.0 && self.vel.y == 0.0 && self.vel.z == 0.0 {
            return true;
        }
        false
    }
}

/// Colisor estático esférico (ex: anel do aro modelado como anel de esferinhas).
#[derive(Clone, Debug)]
pub struct StaticSphere {
    pub pos: Vec3,
    pub radius: f32,
}

/// Colisor estático axis-aligned (ex: tabela do aro, degrau, cubo estático).
/// Ball vs AABB usa "ponto mais próximo dentro da caixa" pra normal e overlap.
#[derive(Clone, Debug)]
pub struct StaticAabb {
    pub min: Vec3,
    pub max: Vec3,
}

pub struct World {
    pub gravity: Vec3,
    pub balls: Vec<Ball>,
    pub static_spheres: Vec<StaticSphere>,
    pub static_aabbs: Vec<StaticAabb>,
    pub floor_y: f32,
    pub restitution: f32,       // coeficiente de restituição (quique)
    pub air_drag: f32,          // perda exponencial de velocidade em vôo
    pub court_half_width: f32,  // X (deve casar com COURT.width/2 do frontend)
    pub court_half_length: f32, // Z (deve casar com COURT.length/2 do frontend)
}

impl World {
    pub fn new() -> Self {
        Self {
            gravity: Vec3::new(0.0, -9.81, 0.0),
            balls: Vec::new(),
            static_spheres: Vec::new(),
            static_aabbs: Vec::new(),
            floor_y: 0.0,
            restitution: 0.65,
            air_drag: 0.02,
            court_half_width: 7.5,
            court_half_length: 5.0,
        }
    }

    /// Avança a simulação por `dt` segundos.
    pub fn step(&mut self, dt: f32) {
        for ball in self.balls.iter_mut() {
            if ball.held_by.is_some() {
                continue;
            }

            // Gravidade + integração semi-implícita.
            ball.vel = ball.vel.add(self.gravity.scale(dt));
            ball.vel = ball.vel.scale(1.0 - self.air_drag * dt);
            ball.pos = ball.pos.add(ball.vel.scale(dt));

            // Colisão com o chão (plano y = floor_y).
            let min_y = self.floor_y + ball.radius;
            if ball.pos.y < min_y {
                ball.pos.y = min_y;
                if ball.vel.y < 0.0 {
                    ball.vel.y = -ball.vel.y * self.restitution;
                    if ball.vel.y < 0.4 {
                        // dead zone: para de quicar
                        ball.vel.y = 0.0;
                    }
                }
            }

            // Atrito com o chão quando em repouso (decay exponencial em XZ).
            if (ball.pos.y - min_y).abs() < 1e-3 && ball.vel.y.abs() < 1e-2 {
                let friction = (-4.0 * dt).exp();
                ball.vel.x *= friction;
                ball.vel.z *= friction;
                if ball.vel.x.abs() < 0.01 {
                    ball.vel.x = 0.0;
                }
                if ball.vel.z.abs() < 0.01 {
                    ball.vel.z = 0.0;
                }
            }

            // Colisão com esferas estáticas (anel do aro).
            for sp in self.static_spheres.iter() {
                let delta = ball.pos.sub(sp.pos);
                let dist = delta.length();
                let min_dist = ball.radius + sp.radius;
                if dist < min_dist && dist > 1e-6 {
                    let normal = delta.scale(1.0 / dist);
                    let overlap = min_dist - dist;
                    ball.pos = ball.pos.add(normal.scale(overlap));
                    let vn = ball.vel.dot(normal);
                    if vn < 0.0 {
                        // reflete a componente normal mantendo a tangencial.
                        ball.vel = ball.vel.sub(normal.scale((1.0 + self.restitution) * vn));
                    }
                }
            }

            // Colisão com AABBs estáticas (ex: tabela do aro).
            // Ponto mais próximo da esfera dentro/na borda da caixa;
            // se a distância for menor que o raio, empurra e reflete.
            for aabb in self.static_aabbs.iter() {
                let nx = ball.pos.x.clamp(aabb.min.x, aabb.max.x);
                let ny = ball.pos.y.clamp(aabb.min.y, aabb.max.y);
                let nz = ball.pos.z.clamp(aabb.min.z, aabb.max.z);
                let delta = Vec3::new(ball.pos.x - nx, ball.pos.y - ny, ball.pos.z - nz);
                let dist_sq = delta.dot(delta);
                let r_sq = ball.radius * ball.radius;
                if dist_sq < r_sq && dist_sq > 1e-12 {
                    let dist = dist_sq.sqrt();
                    let normal = delta.scale(1.0 / dist);
                    let overlap = ball.radius - dist;
                    ball.pos = ball.pos.add(normal.scale(overlap));
                    let vn = ball.vel.dot(normal);
                    if vn < 0.0 {
                        ball.vel = ball.vel.sub(normal.scale((1.0 + self.restitution) * vn));
                    }
                }
            }

            // Colisão com as 4 grades (planos verticais nas bordas da quadra).
            let half_w = self.court_half_width;
            let half_l = self.court_half_length;
            if ball.pos.x > half_w - ball.radius {
                ball.pos.x = half_w - ball.radius;
                if ball.vel.x > 0.0 {
                    ball.vel.x = -ball.vel.x * self.restitution;
                }
            }
            if ball.pos.x < -half_w + ball.radius {
                ball.pos.x = -half_w + ball.radius;
                if ball.vel.x < 0.0 {
                    ball.vel.x = -ball.vel.x * self.restitution;
                }
            }
            if ball.pos.z > half_l - ball.radius {
                ball.pos.z = half_l - ball.radius;
                if ball.vel.z > 0.0 {
                    ball.vel.z = -ball.vel.z * self.restitution;
                }
            }
            if ball.pos.z < -half_l + ball.radius {
                ball.pos.z = -half_l + ball.radius;
                if ball.vel.z < 0.0 {
                    ball.vel.z = -ball.vel.z * self.restitution;
                }
            }
        }

        let n = self.balls.len();
        for i in 0..n {
            for j in (i + 1)..n {
                if self.balls[i].held_by.is_some()
                    || self.balls[j].held_by.is_some()
                    || self.balls[i].is_static() && self.balls[j].is_static()
                {
                    continue;
                }
                resolve_ball_ball(&mut self.balls, i, j, self.restitution);
            }
        }
    }
}

impl Default for World {
    fn default() -> Self {
        Self::new()
    }
}

/// Resolve colisão entre duas esferas de massas iguais
fn resolve_ball_ball(balls: &mut [Ball], i: usize, j: usize, r: f32) {
    let delta = balls[j].pos.sub(balls[i].pos);
    let dist = delta.length();
    let min_dist = balls[i].radius + balls[j].radius;
    if dist >= min_dist || dist < 1e-6 {
        return;
    }

    let normal = delta.scale(1.0 / dist); // aponta de i para j
    let overlap = min_dist - dist;

    // Separação posicional simétrica.
    let push = normal.scale(overlap * 0.5);
    balls[i].pos = balls[i].pos.sub(push);
    balls[j].pos = balls[j].pos.add(push);

    // Impulso ao longo da normal (massas iguais).
    let rel_vel = balls[j].vel.sub(balls[i].vel);
    let vn = rel_vel.dot(normal);
    if vn > 0.0 {
        return;
    } // já se separando

    let j_mag = -(1.0 + r) * vn / 2.0; // > 0 quando vn < 0
    let impulse = normal.scale(j_mag);
    balls[i].vel = balls[i].vel.sub(impulse);
    balls[j].vel = balls[j].vel.add(impulse);
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    fn make_ball(id: u32, pos: Vec3, vel: Vec3) -> Ball {
        Ball {
            id,
            pos,
            vel,
            radius: 0.12,
            held_by: None,
            spawn: pos,
        }
    }

    #[test]
    fn vec3_basic_ops() {
        let a = Vec3::new(1.0, 2.0, 3.0);
        let b = Vec3::new(4.0, 5.0, 6.0);
        assert_eq!(a.add(b), Vec3::new(5.0, 7.0, 9.0));
        assert_eq!(b.sub(a), Vec3::new(3.0, 3.0, 3.0));
        assert_eq!(a.scale(2.0), Vec3::new(2.0, 4.0, 6.0));
        assert_eq!(a.dot(b), 4.0 + 10.0 + 18.0);
    }

    #[test]
    fn vec3_normalize_unit_length() {
        let v = Vec3::new(3.0, 0.0, 4.0);
        let n = v.normalize();
        assert!((n.length() - 1.0).abs() < 1e-5);
        assert!((n.x - 0.6).abs() < 1e-5);
        assert!((n.z - 0.8).abs() < 1e-5);
        assert_eq!(Vec3::ZERO.normalize(), Vec3::ZERO);
    }

    #[test]
    fn ball_falls_with_gravity() {
        let mut w = World::new();
        w.balls
            .push(make_ball(0, Vec3::new(0.0, 5.0, 0.0), Vec3::ZERO));
        let y0 = w.balls[0].pos.y;
        for _ in 0..15 {
            w.step(DT);
        } // ~0.25s
        assert!(w.balls[0].pos.y < y0, "bola não caiu");
        assert!(
            w.balls[0].vel.y < -1.0,
            "velocidade não acumulou: {:?}",
            w.balls[0].vel
        );
    }

    #[test]
    fn ball_bounces_off_floor() {
        let mut w = World::new();
        w.balls.push(make_ball(
            0,
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, -5.0, 0.0),
        ));
        // Simula até a bola voltar a subir.
        let mut bounced = false;
        for _ in 0..60 {
            w.step(DT);
            if w.balls[0].vel.y > 0.5 {
                bounced = true;
                break;
            }
        }
        assert!(bounced, "bola não quicou");
    }

    #[test]
    fn ball_eventually_rests_on_floor() {
        let mut w = World::new();
        w.balls.push(make_ball(
            0,
            Vec3::new(0.0, 2.0, 0.0),
            Vec3::new(0.5, 0.0, 0.5),
        ));
        for _ in 0..1200 {
            w.step(DT);
        } // ~20s
        let b = &w.balls[0];
        let min_y = w.floor_y + b.radius;
        assert!(
            (b.pos.y - min_y).abs() < 0.05,
            "bola não em repouso no chão: y={}",
            b.pos.y
        );
        assert!(
            b.vel.length() < 0.05,
            "bola ainda em movimento: vel={:?}",
            b.vel
        );
    }

    #[test]
    fn held_ball_does_not_move() {
        let mut w = World::new();
        let mut b = make_ball(0, Vec3::new(1.0, 5.0, 2.0), Vec3::ZERO);
        b.held_by = Some("p1".into());
        let original = b.pos;
        w.balls.push(b);
        for _ in 0..60 {
            w.step(DT);
        }
        assert_eq!(w.balls[0].pos, original, "bola na mão se moveu");
        assert_eq!(w.balls[0].vel, Vec3::ZERO);
    }

    #[test]
    fn two_balls_exchange_momentum() {
        let mut w = World::new();
        // Maior raio pra colisão acontecer em pouco tempo.
        let mut b0 = make_ball(0, Vec3::new(-1.0, 1.0, 0.0), Vec3::new(5.0, 0.0, 0.0));
        b0.radius = 0.4;
        let mut b1 = make_ball(1, Vec3::new(1.0, 1.0, 0.0), Vec3::ZERO);
        b1.radius = 0.4;
        // Anula gravidade pra teste 1D limpo.
        w.gravity = Vec3::ZERO;
        w.air_drag = 0.0;
        w.balls.push(b0);
        w.balls.push(b1);

        for _ in 0..30 {
            w.step(DT);
        } // ~0.5s, suficiente pra contato em ~0.24s

        assert!(
            w.balls[1].vel.x > 1.0,
            "ball1 não recebeu momento de ball0: vel1={:?}",
            w.balls[1].vel
        );
        assert!(
            w.balls[0].vel.x < w.balls[1].vel.x,
            "ball0 não desacelerou em relação à ball1: vel0={:?}",
            w.balls[0].vel
        );
    }

    #[test]
    fn ball_bounces_off_static_sphere() {
        let mut w = World::new();
        w.gravity = Vec3::ZERO;
        w.air_drag = 0.0;
        w.static_spheres.push(StaticSphere {
            pos: Vec3::new(2.0, 1.0, 0.0),
            radius: 0.3,
        });
        let mut b = make_ball(0, Vec3::new(0.0, 1.0, 0.0), Vec3::new(5.0, 0.0, 0.0));
        b.radius = 0.2;
        w.balls.push(b);

        for _ in 0..30 {
            w.step(DT);
        }
        let b = &w.balls[0];
        assert!(
            b.vel.x < 0.0,
            "não inverteu velocidade ao bater no aro: vel={:?}",
            b.vel
        );
    }

    #[test]
    fn ball_bounces_off_static_aabb() {
        // Tabela do aro modelada como caixa fina: bola voando em +Z
        // deve bater na face frontal (menor Z) e voltar em -Z.
        let mut w = World::new();
        w.gravity = Vec3::ZERO;
        w.air_drag = 0.0;
        w.static_aabbs.push(StaticAabb {
            min: Vec3::new(-0.9, 3.0, 5.0),
            max: Vec3::new( 0.9, 4.05, 5.05),
        });
        let mut b = make_ball(0, Vec3::new(0.0, 3.5, 4.0), Vec3::new(0.0, 0.0, 6.0));
        b.radius = 0.15;
        w.balls.push(b);

        for _ in 0..30 { w.step(DT); }
        let b = &w.balls[0];
        assert!(b.vel.z < 0.0, "não inverteu velocidade em z: vel={:?}", b.vel);
        // Não atravessou a caixa (ponto mais próximo em z < 5.0).
        assert!(b.pos.z < 5.0, "atravessou a tabela: z={}", b.pos.z);
    }

    #[test]
    fn ball_bounces_off_fence() {
        let mut w = World::new();
        // Bola voando rumo à grade leste (+X).
        let start_x = w.court_half_width - 0.5;
        w.balls.push(make_ball(
            0,
            Vec3::new(start_x, 1.0, 0.0),
            Vec3::new(6.0, 0.0, 0.0),
        ));
        // Sem gravidade pra isolar o teste.
        w.gravity = Vec3::ZERO;

        for _ in 0..30 {
            w.step(DT);
        }
        let b = &w.balls[0];
        assert!(
            b.pos.x <= w.court_half_width,
            "atravessou a grade: x={}",
            b.pos.x
        );
        assert!(
            b.vel.x < 0.0,
            "não inverteu velocidade em x: vel={:?}",
            b.vel
        );
    }
}
