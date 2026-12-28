// The arithmetic of scrolling: how far down you can go, how big the thumb is,
// and where it sits. There is no drawing here, so it is easy to test.

/// The thumb never gets shorter than this, so it can always be grabbed.
const SMALLEST_THUMB: f32 = 16.0;

#[derive(Debug, Clone, Copy)]
pub struct Sizes {
    /// How tall everything is.
    pub content: f32,
    /// How much of it can be seen at once.
    pub view: f32,
    /// The room the thumb can move in: the bar without its two arrows.
    pub track: f32,
}

/// The thumb's top, measured from the top of the track, and its height.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Thumb {
    pub top: f32,
    pub height: f32,
}

impl Sizes {
    /// The furthest down the content can be scrolled.
    pub fn furthest(&self) -> f32 {
        (self.content - self.view).max(0.0)
    }

    /// Keeps a scroll position between the top and the bottom.
    pub fn keep_inside(&self, offset: f32) -> f32 {
        offset.clamp(0.0, self.furthest()).round()
    }

    /// Where to draw the thumb. `None` when everything already fits.
    pub fn thumb(&self, offset: f32) -> Option<Thumb> {
        if self.furthest() <= 0.0 || self.track < SMALLEST_THUMB {
            return None;
        }
        let shown = self.track * self.view / self.content;
        let height = shown.clamp(SMALLEST_THUMB, self.track).round();
        let top = (self.track - height) * offset / self.furthest();
        Some(Thumb {
            top: top.round(),
            height,
        })
    }

    /// The scroll position that puts the thumb's top at `top`.
    pub fn offset_for(&self, top: f32) -> f32 {
        let Some(thumb) = self.thumb(0.0) else {
            return 0.0;
        };
        let room = (self.track - thumb.height).max(1.0);
        self.keep_inside(top / room * self.furthest())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZES: Sizes = Sizes {
        content: 400.0,
        view: 100.0,
        track: 68.0,
    };

    #[test]
    fn scrolling_stops_at_both_ends() {
        assert_eq!(SIZES.keep_inside(-5.0), 0.0);
        assert_eq!(SIZES.keep_inside(900.0), 300.0);
    }

    #[test]
    fn the_thumb_goes_from_one_end_of_the_track_to_the_other() {
        let first = SIZES.thumb(0.0).unwrap();
        let last = SIZES.thumb(300.0).unwrap();
        assert_eq!(first.top, 0.0);
        assert_eq!(last.top + last.height, 68.0);
    }

    #[test]
    fn dragging_the_thumb_to_the_end_shows_the_end() {
        let thumb = SIZES.thumb(0.0).unwrap();
        assert_eq!(SIZES.offset_for(68.0 - thumb.height), 300.0);
    }

    #[test]
    fn there_is_no_thumb_when_everything_fits() {
        let fits = Sizes {
            content: 80.0,
            ..SIZES
        };
        assert_eq!(fits.thumb(0.0), None);
        assert_eq!(fits.offset_for(10.0), 0.0);
    }
}
