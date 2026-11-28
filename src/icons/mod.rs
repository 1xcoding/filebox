use eframe::egui;

mod bookmark;
mod desktop;
mod documents;
mod drive;
mod drive_arrow;
mod draw;
mod file;
mod folder;
mod for_entry;
mod for_location;
mod home;
mod icon_widget;
mod music;
mod pictures;
mod stroke_impl;
mod videos;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Icon {
    Home,
    Desktop,
    Documents,
    Downloads,
    Pictures,
    Music,
    Videos,
    Folder,
    File,
    Bookmark,
    Drive,
}

pub(crate) use draw::draw;
pub(crate) use stroke_impl::stroke;
pub(crate) use for_entry::for_entry;
pub(crate) use for_location::for_location;
pub(crate) use icon_widget::icon_widget;
