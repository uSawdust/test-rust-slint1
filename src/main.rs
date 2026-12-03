// Wykorzystanie narzędzi GenAI w zakresie: szkielet projektu i logika CA (Claude)
slint::include_modules!();

use rand::Rng;
use slint::{Rgb8Pixel, SharedPixelBuffer};
use std::{cell::RefCell, rc::Rc, time::Duration};

struct Grid {
    w: usize,
    h: usize,
    cells: Vec<u32>, // 0 = pusta, >0 = id ziarna
}

impl Grid {
    fn new(w: usize, h: usize) -> Self {
        Self { w, h, cells: vec![0; w * h] }
    }

    fn seed_random(&mut self, n: usize) {
        let mut rng = rand::thread_rng();
        for id in 1..=n as u32 {
            loop {
                let i = rng.gen_range(0..self.cells.len());
                if self.cells[i] == 0 {
                    self.cells[i] = id;
                    break;
                }
            }
        }
    }

    /// main loop
    fn step(&mut self) -> bool {
        let (w, h) = (self.w, self.h);
        let mut next = self.cells.clone();
        let mut changed = false;
        for y in 0..h {
            for x in 0..w {
                let i = y * w + x;
                if self.cells[i] != 0 {
                    continue;
                }
                // sąsiedztwo von Neumanna + periodyczne warunki brzegowe
                let neigh = [
                    y * w + (x + w - 1) % w,
                    y * w + (x + 1) % w,
                    ((y + h - 1) % h) * w + x,
                    ((y + 1) % h) * w + x,
                ];
                if let Some(&id) = neigh.iter().map(|&n| &self.cells[n]).find(|&&c| c != 0) {
                    next[i] = id;
                    changed = true;
                }
            }
        }
        self.cells = next;
        changed
    }

    fn to_image(&self, palette: &[Rgb8Pixel]) -> slint::Image {
        let mut buf = SharedPixelBuffer::<Rgb8Pixel>::new(self.w as u32, self.h as u32);
        for (px, &c) in buf.make_mut_slice().iter_mut().zip(&self.cells) {
            *px = palette[c as usize];
        }
        slint::Image::from_rgb8(buf)
    }
}

fn main() {
    let ui = MainWindow::new().unwrap();
    let grid = Rc::new(RefCell::new(Grid::new(200, 200)));
    let timer = Rc::new(slint::Timer::default());

    // paleta: indeks 0 = białe tło, reszta losowe kolory
    let mut rng = rand::thread_rng();
    let mut pal = vec![Rgb8Pixel { r: 255, g: 255, b: 255 }];
    for _ in 0..1000 {
        pal.push(Rgb8Pixel { r: rng.gen(), g: rng.gen(), b: rng.gen() });
    }
    let palette = Rc::new(pal);

    ui.on_reset({
        let (ui_w, grid, palette) = (ui.as_weak(), grid.clone(), palette.clone());
        move || {
            let ui = ui_w.unwrap();
            let mut g = grid.borrow_mut();
            *g = Grid::new(200, 200);
            g.seed_random(ui.get_n_seeds() as usize);
            ui.set_frame(g.to_image(&palette));
        }
    });

    ui.on_step({
        let (ui_w, grid, palette) = (ui.as_weak(), grid.clone(), palette.clone());
        move || {
            grid.borrow_mut().step();
            ui_w.unwrap().set_frame(grid.borrow().to_image(&palette));
        }
    });

    ui.on_run({
        let (ui_w, grid, palette, timer) =
            (ui.as_weak(), grid.clone(), palette.clone(), timer.clone());
        move || {
            let (ui_w, grid, palette) = (ui_w.clone(), grid.clone(), palette.clone());
            timer.start(slint::TimerMode::Repeated, Duration::from_millis(30), move || {
                grid.borrow_mut().step();
                ui_w.unwrap().set_frame(grid.borrow().to_image(&palette));
            });
        }
    });

    ui.on_stop({
        let timer = timer.clone();
        move || timer.stop()
    });

    ui.invoke_reset(); // start od razu z zarodkami
    ui.run().unwrap();
}