// NOTES
// Use `use rand::RngExt;`

use iced::alignment::Horizontal;
use iced::widget::{button, container, float, pick_list, stack, text};
use iced::{window, Element, Length, Size, Vector};
use rand::RngExt;
use rfd::FileDialog;
use serde::Deserialize;
use std::collections::HashMap;
use std::fs;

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
    subject: Option<String>,
    subjects: Vec<String>,
    index_directory: String,
    showing_question: bool,
    current_card: Option<Card>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            subject: None,
            subjects: Vec::new(),
            index_directory: String::new(),
            showing_question: true,
            current_card: None,
        }
    }
}

#[derive(Debug, Deserialize)]
struct FlashcardIndex {
    subjects: HashMap<String, Subject>,
}

#[derive(Debug, Deserialize)]
struct Subject {
    cards: Vec<Card>,
}

#[derive(Debug, Clone, Deserialize)]
struct Card {
    question: String,
    answer: String,
}

#[derive(Debug, Clone)]
enum Message {
    SubjectSelected(String),
    NextCardClicked,
    FlipCardClicked,
    SearchClicked,
}

fn update(state: &mut State, message: Message) {
    match message {
        Message::SubjectSelected(subject) => {
            state.subject = Some(subject);
            state.current_card = None;
            state.showing_question = true;
        }

        Message::NextCardClicked => {
            if state.index_directory.is_empty() {
                println!("Please select an index.json file first");
                return;
            }

            let contents = match fs::read_to_string(&state.index_directory) {
                Ok(contents) => contents,
                Err(error) => {
                    println!("Could not read file: {}", error);
                    return;
                }
            };

            let index = match serde_json::from_str::<FlashcardIndex>(&contents) {
                Ok(index) => index,
                Err(error) => {
                    println!("Could not parse JSON: {}", error);
                    return;
                }
            };

            let Some(subject_key) = state.subject.as_deref() else {
                println!("Please select a subject");
                return;
            };

            match index.subjects.get(subject_key) {
                Some(subject) => {
                    if subject.cards.is_empty() {
                        println!("No cards found for {}", subject_key);
                        state.current_card = None;
                    } else {
                        let card_index = rand::rng().random_range(0..subject.cards.len());
                        state.current_card = Some(subject.cards[card_index].clone());
                        state.showing_question = true;
                    }
                }
                None => {
                    println!("No subject found for {}", subject_key);
                    state.current_card = None;
                }
            }
        }

        Message::FlipCardClicked => {
            if state.current_card.is_some() {
                state.showing_question = !state.showing_question;
            }
        }

        Message::SearchClicked => {
            if let Some(file) = FileDialog::new().set_directory("~").pick_file() {
                let path = file.to_string_lossy().into_owned();

                let contents = match fs::read_to_string(&path) {
                    Ok(contents) => contents,
                    Err(error) => {
                        println!("Could not read file: {}", error);
                        return;
                    }
                };

                let index = match serde_json::from_str::<FlashcardIndex>(&contents) {
                    Ok(index) => index,
                    Err(error) => {
                        println!("Could not parse JSON: {}", error);
                        return;
                    }
                };

                let mut subjects: Vec<String> = index.subjects.keys().cloned().collect();
                subjects.sort();

                state.index_directory = path;
                state.subjects = subjects;
                state.subject = None;
                state.current_card = None;
                state.showing_question = true;

                println!("Loaded index: {}", state.index_directory);
            }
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

    let version = "0.1d";
    let version_text = place_at(text(version), 600.0, 5.0);

    let subject_picker = place_at(
        pick_list(
            state.subjects.clone(),
            state.subject.as_ref(),
            Message::SubjectSelected,
        )
        .placeholder("Choose a subject")
        .width(300),
        2.0,
        2.0,
    );

    let next_card_button = place_at(
        button("Next Card").on_press(Message::NextCardClicked),
        2.0,
        325.0,
    );

    let flip_card_button = place_at(
        button("Flip Card").on_press(Message::FlipCardClicked),
        550.0,
        325.0,
    );

    let search_index_button = place_at(
        button("Search").on_press(Message::SearchClicked),
        305.0,
        2.0,
    );

    let card_text = match &state.current_card {
        Some(card) if state.showing_question => card.question.as_str(),
        Some(card) => card.answer.as_str(),
        None => "Choose a subject, then click Next Card",
    };

    let card_display = place_at(
        container(
            text(card_text)
                .size(20)
                .width(Length::Fill)
                .align_x(Horizontal::Center),
        )
        .width(Length::Fixed(500.0))
        .height(Length::Fixed(220.0))
        .padding(24)
        .center_x(Length::Fill)
        .center_y(Length::Fill),
        0.0,
        0.0,
    );

    stack![
        background,
        version_text,
        subject_picker,
        flip_card_button,
        next_card_button,
        search_index_button,
        card_display,
    ]
    .into()
}
