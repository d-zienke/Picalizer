//! Picalizer GUI - Simple image converter interface

use iced::widget::{button, column, container, pick_list, slider, text};
use iced::{Alignment, Element, Length, Task};
use picalizer_core::{Converter, EncodeOptions, OutputFormat};
use std::path::PathBuf;

fn main() -> iced::Result {
    env_logger::init();
    iced::application("Picalizer - Image Converter", Picalizer::update, Picalizer::view)
        .window_size((600.0, 400.0))
        .run()
}

#[derive(Debug, Clone)]
enum Message {
    SelectFile,
    FileSelected(Option<PathBuf>),
    FormatSelected(OutputFormat),
    QualityChanged(u8),
    Convert,
    ConversionComplete(Result<String, String>),
}

struct Picalizer {
    input_file: Option<PathBuf>,
    output_format: OutputFormat,
    quality: u8,
    status: String,
    converting: bool,
}

impl Default for Picalizer {
    fn default() -> Self {
        Self {
            input_file: None,
            output_format: OutputFormat::Jpeg,
            quality: 92,
            status: "Ready".to_string(),
            converting: false,
        }
    }
}

impl Picalizer {
    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::SelectFile => {
                self.status = "Selecting file...".to_string();
                Task::perform(
                    async {
                        rfd::AsyncFileDialog::new()
                            .add_filter("Images", &["heic", "heif", "jpg", "jpeg", "png", "webp"])
                            .pick_file()
                            .await
                            .map(|handle| handle.path().to_path_buf())
                    },
                    Message::FileSelected,
                )
            }
            Message::FileSelected(path) => {
                if let Some(p) = path {
                    self.status = format!("Selected: {}", p.display());
                    self.input_file = Some(p);
                } else {
                    self.status = "No file selected".to_string();
                }
                Task::none()
            }
            Message::FormatSelected(format) => {
                self.output_format = format;
                Task::none()
            }
            Message::QualityChanged(quality) => {
                self.quality = quality;
                Task::none()
            }
            Message::Convert => {
                if let Some(input_path) = &self.input_file {
                    self.converting = true;
                    self.status = "Converting...".to_string();

                    let input_path = input_path.clone();
                    let output_format = self.output_format;
                    let quality = self.quality;

                    Task::perform(
                        async move {
                            convert_image(input_path, output_format, quality).await
                        },
                        Message::ConversionComplete,
                    )
                } else {
                    self.status = "Please select a file first".to_string();
                    Task::none()
                }
            }
            Message::ConversionComplete(result) => {
                self.converting = false;
                match result {
                    Ok(output_path) => {
                        self.status = format!("✅ Saved: {}", output_path);
                    }
                    Err(e) => {
                        self.status = format!("❌ Error: {}", e);
                    }
                }
                Task::none()
            }
        }
    }

    fn view(&self) -> Element<Message> {
        let title = text("Picalizer - Image Converter")
            .size(24)
            .width(Length::Fill);

        let file_button = button("Select Image File")
            .on_press(Message::SelectFile)
            .padding(10);

        let file_info = if let Some(path) = &self.input_file {
            text(format!("File: {}", path.display()))
        } else {
            text("No file selected")
        };

        let format_picker = pick_list(
            OutputFormat::all(),
            Some(self.output_format),
            Message::FormatSelected,
        )
        .placeholder("Select format");

        let quality_slider = slider(1..=100, self.quality, Message::QualityChanged)
            .step(1);

        let quality_text = text(format!("Quality: {}", self.quality));

        let convert_button = if self.converting {
            button("Converting...").padding(10)
        } else {
            button("Convert")
                .on_press(Message::Convert)
                .padding(10)
        };

        let status_text = text(&self.status).size(14);

        let content = column![
            title,
            file_button,
            file_info,
            text("Output Format:"),
            format_picker,
            text(""),
            quality_text,
            quality_slider,
            text(""),
            convert_button,
            text(""),
            status_text,
        ]
        .spacing(10)
        .padding(20)
        .align_x(Alignment::Center);

        container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .into()
    }
}

async fn convert_image(
    input_path: PathBuf,
    output_format: OutputFormat,
    quality: u8,
) -> Result<String, String> {
    // Read input file
    let input_data = std::fs::read(&input_path)
        .map_err(|e| format!("Failed to read file: {}", e))?;

    // Convert
    let converter = Converter::new();
    let options = EncodeOptions::new(quality);
    let output_data = converter
        .convert(&input_data, output_format, &options)
        .map_err(|e| format!("Conversion failed: {}", e))?;

    // Generate output filename
    let output_path = input_path
        .with_extension(output_format.extension());

    // Save
    std::fs::write(&output_path, output_data)
        .map_err(|e| format!("Failed to save file: {}", e))?;

    Ok(output_path.display().to_string())
}
