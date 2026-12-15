use macroquad::prelude::*;
use macroquad::rand::{gen_range, rand};


const SX: usize = 250;
const SY: usize = 250;

fn prob(percent: f32) -> bool {
    (rand() as f32 / u32::MAX as f32) < percent.abs()
}

fn tot_vel(x: f32, y: f32) -> f32 {
    ((x.powi(2)) + (y.powi(2))).powf(0.5)
}

fn calc_particles(mut particles: Vec<Vec<Option<(f32, f32)>>>, mut map: Vec<Vec<i32>>) -> (Vec<Vec<Option<(f32, f32)>>>, Vec<Vec<i32>>) {
    
    let mut oldpart = particles;
    let mut newpart = oldpart.clone();
    
    for px in 0..oldpart.len() {
        for py in 0..oldpart[px].len() {
            if let Some((mut vx, mut vy)) = oldpart[px][py] {
                
                let mut overlap = true;
                while overlap {
                    let nx_i = px as isize + if prob(vx) { if vx > 0.0 { 1 } else { -1 } } else { 0 };
                    let ny_i = py as isize + if prob(vy) { if vy > 0.0 { 1 } else { -1 } } else { 0 };
                    
                    if nx_i < 0 || ny_i < 0 || nx_i >= SX as isize || ny_i >= SY as isize {
                        newpart[px][py] = None;
                        break;
                    }
                    
                    let nx = nx_i as usize;
                    let ny = ny_i as usize;
                    
                    if map[nx][ny] == 0 {
                        if gen_range(0, 11) == 0 {
                            map[nx][ny] = 100;
                            if gen_range(0, 11) == 0 {
                                newpart[px][py] = None;
                            }
                        } else {
                            std::mem::swap(&mut vx, &mut vy);
                            if gen_range(0, 2) == 0 {
                                vx = -vx;
                            } else {
                                vy = -vy;
                            }
                            newpart[px][py] = Some((vx, vy));
                        }
                        overlap = false;
                        continue;
                    } else {
                        map[nx][ny] = 100;
                    }
                    if oldpart[nx][ny].is_none() || (px == nx && py == ny) {
                        newpart[px][py] = None;
                        newpart[nx][ny] = oldpart[px][py];
                        overlap = false;
                        continue;
                    } else {
                        let (ox, oy) = oldpart[nx][ny].unwrap();
                        let (mut nvx, mut nvy) = ((ox + vx + vx) / 3.0, (oy + vy + vy) / 3.0); // Avarage Vel
                        let (mut nox, mut noy) = ((ox + ox + vx) / 3.0, (oy + oy + vy) / 3.0); // Avarage Vel
                        let tpv = tot_vel(vx, vy); // Old Main Vel
                        let tlv = tot_vel(ox, oy); // Old Xtra Vel
                        let tnv = tot_vel(nvx, nvy); // New Main Vel
                        let tov = tot_vel(nox, noy); // New Xtra Vel
                        
                        let tnc = tpv / tnv; // Get Vel Change on Main
                        let toc = tlv / tov; // Get Vel Change on Xtra
                        
                        nvx *= tnc; // Adjust Vel To maintain NRG
                        nvy *= tnc; // Adjust Vel To maintain NRG
                        
                        nox *= toc; // Adjust Vel To maintain NRG
                        noy *= toc; // Adjust Vel To maintain NRG
                        
                        oldpart[nx][ny] = Some((nox, noy));
                        newpart[px][py] = Some((nvx, nvy));
                        println!("{} {}", nvx, nvy);
                        overlap = false;
                        continue;
                    }
                }
            }
        }
    }
    
    for x in 0..map.len() {
        for y in 0..map[x].len() {
            if map[x][y] != 0 {
                map[x][y] -= 1;
            }
        }
    }
    
    (newpart, map)
}

fn window_conf() -> Conf {
    Conf {
        window_title: "riverSim".to_owned(),
        window_width: SX as i32,
        window_height: SY as i32,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut map = vec![vec![0; SX]; SY];
    let mut particles: Vec<Vec<Option<(f32, f32)>>> = vec![vec![None; SX]; SY];
    let dir = (0.99, 0.9999);
    
    loop {
        clear_background(Color::from_rgba(0, 255, 0, 255));
        
        for x in 0..SX {
            for y in 0..SY {
                if particles[x][y].is_some() {
                    draw_rectangle(x as f32, y as f32, 1.0, 1.0, Color::from_rgba(0, 0, 255, 255));
                }
            }
        }
        
        for _ in 0..1 {
            particles[0][0] = Some(dir);
            particles[0][1] = Some(dir);
            particles[0][2] = Some(dir);
            particles[1][0] = Some(dir);
            particles[2][0] = Some(dir);
            
            (particles, map) = calc_particles(particles, map);
        }
        
        next_frame().await;
    }
}
