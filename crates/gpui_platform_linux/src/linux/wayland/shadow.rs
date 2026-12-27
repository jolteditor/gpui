//! The shadow around a window, which Wayland compositors leave to the client.
//!
//! It's made of subsurfaces below the window's surface that take no input. Unlike a shadow drawn
//! into the window itself, it doesn't change the window's size, its coordinates or where it can be
//! clicked.

use std::{
    fs::File,
    io::{self, Write as _},
    os::fd::{AsFd as _, FromRawFd as _},
};

use gpui::{Bounds, ClientShadow, Pixels, Point, Size, point, size};
use wayland_client::{
    Connection, Dispatch, QueueHandle,
    protocol::{wl_buffer, wl_shm, wl_subsurface, wl_surface},
};

use crate::linux::{Globals, WaylandClientStatePtr};

/// Marks the shadows' buffers, each of which is used once.
struct ShadowBuffer;

impl Dispatch<wl_buffer::WlBuffer, ShadowBuffer> for WaylandClientStatePtr {
    fn event(
        _: &mut Self,
        buffer: &wl_buffer::WlBuffer,
        event: wl_buffer::Event,
        _: &ShadowBuffer,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let wl_buffer::Event::Release = event {
            buffer.destroy();
        }
    }
}

struct Piece {
    surface: wl_surface::WlSurface,
    subsurface: wl_subsurface::WlSubsurface,
}

impl Drop for Piece {
    fn drop(&mut self) {
        self.subsurface.destroy();
        self.surface.destroy();
    }
}

/// The surfaces of one window's shadow. They have to be dropped before the window's surface.
pub(super) struct ShadowSurfaces {
    pieces: [Piece; 4],
    shown: Option<(Shape, Bounds<i32>)>,
}

impl ShadowSurfaces {
    /// `None` if the compositor doesn't support subsurfaces.
    pub(super) fn new(globals: &Globals, window: &wl_surface::WlSurface) -> Option<Self> {
        let subcompositor = globals.subcompositor.as_ref()?;
        let no_input = globals.compositor.create_region(&globals.qh, ());
        let pieces = std::array::from_fn(|_| {
            let surface = globals.compositor.create_surface(&globals.qh, ());
            let subsurface = subcompositor.get_subsurface(&surface, window, &globals.qh, ());
            subsurface.place_below(window);
            surface.set_input_region(Some(&no_input));
            Piece {
                surface,
                subsurface,
            }
        });
        no_input.destroy();
        Some(Self {
            pieces,
            shown: None,
        })
    }

    /// Puts the shadow around `window`, which is relative to the window's surface, or hides it.
    ///
    /// Subsurfaces are synchronized with their parent, so the change shows together with the next
    /// commit of the window's surface.
    pub(super) fn update(
        &mut self,
        globals: &Globals,
        shadow: Option<ClientShadow>,
        window: Bounds<Pixels>,
    ) {
        let window = window.map(|value| value.to_i32());
        let wanted = shadow
            .and_then(Shape::new)
            .filter(|_| window.size.width > 0 && window.size.height > 0)
            .map(|shape| (shape, window));
        if self.shown == wanted {
            return;
        }
        let Some((shape, _)) = wanted else {
            for piece in &self.pieces {
                piece.surface.attach(None, 0, 0);
                piece.surface.commit();
            }
            self.shown = None;
            return;
        };

        let window_size = window.size.map(|side| side as usize);
        let parts = shape.parts(window_size);
        let buffers = match create_buffers(globals, &parts, &shape.pixels(window_size, &parts)) {
            Ok(buffers) => buffers,
            Err(error) => {
                log::error!("failed to draw a window's shadow: {error}");
                return;
            }
        };
        for ((piece, part), buffer) in self.pieces.iter().zip(&parts).zip(&buffers) {
            piece.subsurface.set_position(
                window.origin.x + part.origin.x,
                window.origin.y + part.origin.y,
            );
            piece.surface.attach(buffer.as_ref(), 0, 0);
            piece.surface.damage(0, 0, i32::MAX, i32::MAX);
            piece.surface.commit();
        }
        self.shown = wanted;
    }
}

/// Buffers holding `pixels`, which are those of one part after another. A part without pixels has
/// no buffer, since a buffer can't be empty.
fn create_buffers(
    globals: &Globals,
    parts: &[Part; 4],
    pixels: &[u8],
) -> io::Result<[Option<wl_buffer::WlBuffer>; 4]> {
    // SAFETY: the name is a valid C string, and nothing else owns the new file descriptor.
    let mut file = unsafe {
        let fd = libc::memfd_create(c"gpui-window-shadow".as_ptr(), libc::MFD_CLOEXEC);
        if fd == -1 {
            return Err(io::Error::last_os_error());
        }
        File::from_raw_fd(fd)
    };
    file.write_all(pixels)?;
    let pool = globals
        .shm
        .create_pool(file.as_fd(), pixels.len() as i32, &globals.qh, ());
    let mut offset = 0;
    let buffers = parts.each_ref().map(|part| {
        let (width, height) = (part.size.width as i32, part.size.height as i32);
        if width == 0 || height == 0 {
            return None;
        }
        let buffer = pool.create_buffer(
            offset,
            width,
            height,
            width * 4,
            wl_shm::Format::Argb8888,
            &globals.qh,
            ShadowBuffer,
        );
        offset += width * 4 * height;
        Some(buffer)
    });
    pool.destroy();
    Ok(buffers)
}

/// A part of what's around a window, relative to the window's top left corner.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Part {
    origin: Point<i32>,
    size: Size<usize>,
}

/// A [`ClientShadow`] in whole pixels: a black rectangle with round corners and the window's size,
/// blurred by a square twice as wide as the shadow reaches.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Shape {
    reach: usize,
    corner_radius: f32,
    opacity: f32,
}

impl Shape {
    /// `None` if nothing of the shadow would show.
    fn new(shadow: ClientShadow) -> Option<Self> {
        let reach = f32::from(shadow.reach).round() as usize;
        (reach > 0 && shadow.opacity > 0.).then(|| Self {
            reach,
            corner_radius: f32::from(shadow.corner_radius).max(0.),
            opacity: shadow.opacity.min(1.),
        })
    }

    /// How far from a corner the shadow differs from that of a straight edge.
    fn corner(self) -> usize {
        self.reach + self.corner_radius as usize + 2
    }

    /// The window's size with the shadow on all sides.
    fn outer(self, window: Size<usize>) -> Size<usize> {
        window.map(|side| side + 2 * self.reach)
    }

    /// The alpha of each pixel in and around a window, row by row.
    fn alphas(self, window: Size<usize>) -> Vec<u8> {
        let outer = self.outer(window);
        let mut shape = vec![0.; outer.width * outer.height];
        for y in 0..window.height {
            for x in 0..window.width {
                shape[(y + self.reach) * outer.width + x + self.reach] = coverage(
                    distance_to_side(x, window.width),
                    distance_to_side(y, window.height),
                    self.corner_radius,
                );
            }
        }
        let rows = (0..outer.height)
            .flat_map(|y| self.blur(outer.width, |x| shape[y * outer.width + x]))
            .collect::<Vec<_>>();
        let columns = (0..outer.width)
            .map(|x| self.blur(outer.height, |y| rows[y * outer.width + x]))
            .collect::<Vec<_>>();
        // The sums are exact, since coverages are multiples of 1/64. Dividing only once keeps
        // the result independent of the window's size.
        let summed = (2 * self.reach).pow(2) as f32;
        (0..outer.height)
            .flat_map(|y| columns.iter().map(move |column| column[y]))
            .map(|sum| (sum / summed * self.opacity * 255.) as u8)
            .collect()
    }

    /// The sum of the `2 * reach` values around each value. That's one fewer after it than before
    /// it, so the shadow is a pixel shorter on the left and at the top.
    fn blur(self, len: usize, value: impl Fn(usize) -> f32) -> Vec<f32> {
        let mut sums = Vec::with_capacity(len + 1);
        let mut sum = 0.;
        sums.push(sum);
        for index in 0..len {
            sum += value(index);
            sums.push(sum);
        }
        (0..len)
            .map(|index| {
                let start = index.saturating_sub(self.reach);
                let end = (index + self.reach).min(len);
                sums[end] - sums[start]
            })
            .collect()
    }

    /// Everything around the window, without its middle: the whole width above and below, and what
    /// remains at the sides. They reach into the window at the corners, in case those are round.
    fn parts(self, window: Size<usize>) -> [Part; 4] {
        let reach = self.reach as i32;
        let outer = self.outer(window);
        let inside = self.corner().min(window.height / 2);
        let end = size(outer.width, self.reach + inside);
        let side = size(self.reach, window.height - 2 * inside);
        [
            Part {
                origin: point(-reach, -reach),
                size: end,
            },
            Part {
                origin: point(-reach, (window.height - inside) as i32),
                size: end,
            },
            Part {
                origin: point(-reach, inside as i32),
                size: side,
            },
            Part {
                origin: point(window.width as i32, inside as i32),
                size: side,
            },
        ]
    }

    /// The premultiplied `Argb8888` pixels of one part after another.
    fn pixels(self, window: Size<usize>, parts: &[Part]) -> Vec<u8> {
        // A large window's shadow is that of a small window with its middle stretched.
        let small = window.map(|side| side.min(2 * self.corner() + 1));
        let alphas = self.alphas(small);
        let stride = self.outer(small).width;
        let to_small = |position: i32, side: usize, small: usize| {
            let position = (position + self.reach as i32) as usize;
            let middle = self.reach + small / 2;
            let remaining = side + 2 * self.reach - position;
            if position < middle {
                position
            } else if remaining <= middle {
                small + 2 * self.reach - remaining
            } else {
                middle
            }
        };
        let count = parts.iter().map(|part| part.size.width * part.size.height);
        let mut pixels = Vec::with_capacity(count.sum::<usize>() * 4);
        for part in parts {
            for y in part.origin.y..part.origin.y + part.size.height as i32 {
                let row = to_small(y, window.height, small.height) * stride;
                for x in part.origin.x..part.origin.x + part.size.width as i32 {
                    let alpha = alphas[row + to_small(x, window.width, small.width)];
                    // Black is zero in all colors, whatever the byte order.
                    pixels.extend_from_slice(&(u32::from(alpha) << 24).to_ne_bytes());
                }
            }
        }
        pixels
    }
}

/// The distance from the middle of a pixel to the nearer end of a side. Round corners are a quarter
/// of a pixel farther right and down than the straight edges.
fn distance_to_side(position: usize, side: usize) -> f32 {
    (position as f32 + 0.25).min((side - 1 - position) as f32 + 0.75)
}

/// How much of a pixel is inside a rectangle with round corners, given the distances from the
/// pixel's middle to the nearest sides.
fn coverage(x: f32, y: f32, radius: f32) -> f32 {
    const SAMPLES: usize = 8;
    let beyond_center = |distance: f32, sample: usize| {
        let distance = distance - 0.5 + (sample as f32 + 0.5) / SAMPLES as f32;
        (radius - distance.max(0.)).max(0.)
    };
    let inside = (0..SAMPLES * SAMPLES)
        .filter(|sample| {
            let x = beyond_center(x, sample / SAMPLES);
            let y = beyond_center(y, sample % SAMPLES);
            x.hypot(y) <= radius
        })
        .count();
    inside as f32 / (SAMPLES * SAMPLES) as f32
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::px;

    fn shape(reach: f32, corner_radius: f32, opacity: f32) -> Shape {
        Shape::new(ClientShadow {
            reach: px(reach),
            corner_radius: px(corner_radius),
            opacity,
        })
        .unwrap()
    }

    #[test]
    fn shadow_fades_away_from_the_window() {
        const SIDE: usize = 100;
        let alpha = |shape: Shape, x: usize, y: usize| {
            shape.alphas(size(SIDE, SIDE))[y * (SIDE + 2 * shape.reach) + x]
        };
        let right = |shape: Shape| {
            (0..shape.reach)
                .map(|distance| alpha(shape, shape.reach + SIDE + distance, SIDE / 2))
                .collect::<Vec<_>>()
        };
        let left = |shape: Shape| {
            (0..shape.reach)
                .map(|distance| alpha(shape, shape.reach - 1 - distance, SIDE / 2))
                .collect::<Vec<_>>()
        };
        let large = shape(10., 10.5, 0.627);
        assert_eq!(right(large), [79, 71, 63, 55, 47, 39, 31, 23, 15, 7]);
        assert_eq!(left(large), [71, 63, 55, 47, 39, 31, 23, 15, 7, 0]);
        let small = shape(5., 5.5, 0.25);
        assert_eq!(right(small), [31, 25, 19, 12, 6]);
        assert_eq!(left(small), [25, 19, 12, 6, 0]);

        // It's lighter around the corners, and more so around round ones.
        let corner = |shape: Shape| alpha(shape, shape.reach + SIDE, shape.reach + SIDE);
        assert!(corner(large) < corner(shape(10., 0., 0.627)));
        assert!(corner(shape(10., 0., 0.627)) < 79);
    }

    #[test]
    fn parts_cover_what_is_around_the_window_once() {
        let shape = shape(5., 5.5, 0.25);
        for (width, height) in [(300, 200), (40, 30), (12, 7), (1, 1)] {
            let window = size(width, height);
            let outer = shape.outer(window);
            let expected = shape.alphas(window);
            let parts = shape.parts(window);
            let pixels = shape.pixels(window, &parts);
            let mut pixels = pixels.chunks_exact(4);
            let mut covered = vec![0; expected.len()];
            for part in parts {
                for y in part.origin.y..part.origin.y + part.size.height as i32 {
                    for x in part.origin.x..part.origin.x + part.size.width as i32 {
                        let reach = shape.reach as i32;
                        let index = (y + reach) as usize * outer.width + (x + reach) as usize;
                        let pixel = pixels.next().unwrap().try_into().unwrap();
                        assert_eq!(
                            u32::from_ne_bytes(pixel),
                            u32::from(expected[index]) << 24,
                            "at {x}, {y} of {width}x{height}"
                        );
                        covered[index] += 1;
                    }
                }
            }
            assert!(pixels.next().is_none());
            for (index, count) in covered.iter().enumerate() {
                let (x, y) = (index % outer.width, index / outer.width);
                let is_inside = (shape.reach..shape.reach + width).contains(&x)
                    && (shape.reach..shape.reach + height).contains(&y);
                assert!(
                    *count == 1 || is_inside && *count == 0,
                    "{count} times at {x}, {y} of {width}x{height}"
                );
            }
        }
    }

    #[test]
    fn an_invisible_shadow_has_no_shape() {
        let shadow = ClientShadow {
            reach: px(10.),
            corner_radius: px(0.),
            opacity: 0.5,
        };
        assert!(Shape::new(shadow).is_some());
        assert!(
            Shape::new(ClientShadow {
                reach: px(0.),
                ..shadow
            })
            .is_none()
        );
        assert!(
            Shape::new(ClientShadow {
                opacity: 0.,
                ..shadow
            })
            .is_none()
        );
    }
}
