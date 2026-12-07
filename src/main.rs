// NOTES
// Use `use rand::RngExt;`

use iced::widget::{button, container, float, stack, text, text_editor, text_input};
use iced::{Element, Length, Size, Vector, window};

pub fn main() -> iced::Result {
    iced::application(State::default, update, view)
        .title("Flashed!")
        .window(window::Settings {
            size: Size::new(640.0, 360.0),
            resizable: false,
            ..window::Settings::default()
        })
        .run()
}

struct State {
    subject: String,
}

impl Default for State {
    fn default() -> Self {
        Self {
            subject: String::new(),
        }
    }
}

#[derive(Debug, Clone)]
enum Message {
    SubjectChanged(String),
    NextCardClicked,
    FlipCardClicked,
}

fn update(state: &mut State, message: Message) {
    match message {
        Message::SubjectChanged(new_text) => state.subject = new_text,
        Message::NextCardClicked => {
            println!("Next Card Clicked!");
        }
        Message::FlipCardClicked => {
            println!("Flip Card Clicked!");
        }
    }
}

fn place_at<'a>(widget: impl Into<Element<'a, Message>>, x: f32, y: f32) -> Element<'a, Message> {
    float(widget)
        .translate(move |_bounds, _viewport| Vector::new(x, y))
        .into()
}

fn view(state: &State) -> Element<'_, Message> {
    let background = container("").width(Length::Fill).height(Length::Fill);

    let subject_entry = place_at(
        text_input("Subject to revise", &state.subject)
            .on_input(Message::SubjectChanged)
            .width(300),
        2.0,
        2.0,
    );

    // So the user can get a new card
    let next_card_button = place_at(
        button("Next Card").on_press(Message::NextCardClicked),
        2.0,
        325.0,
    );

    // So the user can get see the answer/question
    let flip_card_button = place_at(
        button("Flip Card").on_press(Message::FlipCardClicked),
        550.0,
        325.0,
    );

    stack![
        background,
        subject_entry,
        flip_card_button,
        next_card_button,
    ]
    .into()
}
