use iced::{
    widget::canvas::{self, Canvas, Geometry, Path, Stroke},
    mouse,
    Color, Element, Length, Point, Rectangle, Renderer, Theme,
};
use std::f32::consts::PI;

pub struct SystemArcs {
    cpu_percent: f32,
    ram_percent: f32,
    outer_label: String,
    inner_label: String,
    outer_color: Color,
    inner_color: Color,
}

impl SystemArcs {
    pub fn new(cpu_percent: f32, ram_percent: f32) -> Self {
        Self::with_labels(
            cpu_percent,
            ram_percent,
            "CPU".to_string(),
            "RAM".to_string(),
            Color::from_rgb8(255, 0, 255),
            Color::from_rgb8(0, 255, 255),
        )
    }

    pub fn with_labels(
        outer_percent: f32,
        inner_percent: f32,
        outer_label: String,
        inner_label: String,
        outer_color: Color,
        inner_color: Color,
    ) -> Self {
        Self {
            cpu_percent: outer_percent,
            ram_percent: inner_percent,
            outer_label,
            inner_label,
            outer_color,
            inner_color,
        }
    }

    pub fn view(&self) -> Element<'_, ()> {
        Canvas::new(self)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }
}

impl canvas::Program<()> for SystemArcs {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        
        // Scale radii based on bounds size - 25% larger than before
        let scale = bounds.width.min(bounds.height);
        let outer_radius = scale * 0.5625;
        let outer_stroke_width = scale * 0.0375;
        
        // Inner arc (RAM - Cyan)
        let inner_radius = scale * 0.45;
        let inner_stroke_width = scale * 0.0375;
        
        // Adjust center to prevent clipping at top
        // Arc extends from 270° through 0° (top) to 120°
        // Vertical extent: top at (center.y - radius), bottom at (center.y + radius * sin(120°))
        let center = Point::new(
            bounds.width / 2.0,
            bounds.height / 2.0 + outer_radius * 0.15,  // Move center down 15%
        );

        // Draw background arcs (gray outline) - full 210° arc
        self.draw_fixed_arc(
            &mut frame,
            center,
            outer_radius,
            Color::from_rgb8(20, 20, 20),
            outer_stroke_width,
        );
        
        self.draw_fixed_arc(
            &mut frame,
            center,
            inner_radius,
            Color::from_rgb8(20, 20, 20),
            inner_stroke_width,
        );

        // Draw filled arcs based on percentage
        // Outer arc (CPU or GPU - custom color)
        if self.cpu_percent > 0.0 {
            self.draw_percentage_arc(
                &mut frame,
                center,
                outer_radius,
                self.cpu_percent,
                self.outer_color,
                outer_stroke_width,
            );
        }

        // Inner arc (RAM or Temp - custom color)
        if self.ram_percent > 0.0 {
            self.draw_percentage_arc(
                &mut frame,
                center,
                inner_radius,
                self.ram_percent,
                self.inner_color,
                inner_stroke_width,
            );
        }

        // Draw labels
        self.draw_labels(&mut frame, center, outer_radius, inner_radius);

        vec![frame.into_geometry()]
    }
}

impl SystemArcs {
    // Arc spans from 270° (left) through 0° (top) to 120° (lower-right) = 210° total
    // Start: 270° = π radians (left)
    // End: 120° = π/6 radians (lower-right)
    // Arc span: 210° = 7π/6 radians
    const ARC_START: f32 = PI; // 270° in their system, left side
    const ARC_SPAN: f32 = 7.0 * PI / 6.0; // 210° arc
    
    fn draw_fixed_arc(
        &self,
        frame: &mut canvas::Frame,
        center: Point,
        radius: f32,
        color: Color,
        stroke_width: f32,
    ) {
        let start_angle = Self::ARC_START;
        let end_angle = Self::ARC_START + Self::ARC_SPAN;

        let path = Path::new(|builder| {
            builder.arc(canvas::path::Arc {
                center,
                radius,
                start_angle: start_angle.into(),
                end_angle: end_angle.into(),
            });
        });

        frame.stroke(
            &path,
            Stroke::default().with_width(stroke_width).with_color(color),
        );
    }
    
    fn draw_percentage_arc(
        &self,
        frame: &mut canvas::Frame,
        center: Point,
        radius: f32,
        percentage: f32,
        color: Color,
        stroke_width: f32,
    ) {
        let start_angle = Self::ARC_START;
        let end_angle = Self::ARC_START + (percentage * Self::ARC_SPAN);

        let path = Path::new(|builder| {
            builder.arc(canvas::path::Arc {
                center,
                radius,
                start_angle: start_angle.into(),
                end_angle: end_angle.into(),
            });
        });

        frame.stroke(
            &path,
            Stroke::default().with_width(stroke_width).with_color(color),
        );
    }

    fn draw_labels(&self, frame: &mut canvas::Frame, center: Point, outer_radius: f32, _inner_radius: f32) {
        // Scale text based on canvas width (more reliable than radius)
        let scale = frame.width();
        let main_label_size = (scale * 0.05).max(14.0);
        let percentage_label_size = (scale * 0.04).max(12.0);
        
        // Outer arc label (CPU/GPU)
        frame.fill_text(canvas::Text {
            content: format!("{}: {:.0}%", self.outer_label, self.cpu_percent * 100.0),
            position: Point::new(center.x - main_label_size * 6.4, center.y - main_label_size * -1.6),
            color: self.outer_color,
            size: main_label_size.into(),
            ..canvas::Text::default()
        });

        // Inner arc label (RAM/Temp)
        frame.fill_text(canvas::Text {
            content: format!("{}: {:.0}%", self.inner_label, self.ram_percent * 100.0),
            position: Point::new(center.x - main_label_size * 6.4, center.y + main_label_size * 0.6),
            color: self.inner_color,
            size: main_label_size.into(),
            ..canvas::Text::default()
        });

        // Percentage markers around the arc: 0%, 25%, 50%, 75%, 100%
        // These correspond to angles: 270°, 315°, 0°, 45°, 120° in user's system
        // Position them inside the arcs, nested between outer and inner arcs
        let percentages = [0.0, 0.25, 0.5, 0.75, 1.0];
        let marker_offset = scale * 0.12;
        for &pct in &percentages {
            let angle = Self::ARC_START + (pct * Self::ARC_SPAN);
            let label_radius = outer_radius - marker_offset;  // Inside the arcs
            let x = center.x + angle.cos() * label_radius;
            let y = center.y + angle.sin() * label_radius;

            frame.fill_text(canvas::Text {
                content: format!("{:.0}", pct * 100.0),
                position: Point::new(x - percentage_label_size * 0.6, y - percentage_label_size * 0.4),
                color: Color::from_rgb8(255, 0, 255),  // Pink/Magenta
                size: percentage_label_size.into(),
                ..canvas::Text::default()
            });
        }
    }
}
