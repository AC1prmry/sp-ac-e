use miniquad::{EventHandler, GlContext, RenderingBackend};
use miniquad::conf::Conf;

struct Window {
    ctx: GlContext
}

impl EventHandler for Window {
    fn update(&mut self) {}

    fn draw(&mut self) {
        self.ctx.clear(Some((0., 1., 0., 1.)), None, None);
    }
}

fn main() {
    tracing_subscriber::fmt::init();

    miniquad::start(
        Conf {
            window_title: "Miniquad".to_string(),
            window_width: 1024,
            window_height: 768,
            fullscreen: false,
            ..Default::default()
        },
        || {
            Box::new(Window {
                ctx: GlContext::new()
            })
        }
    );
}
