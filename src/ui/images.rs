use std::collections::{HashMap, HashSet};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use egui::{ColorImage, Context, TextureHandle, TextureOptions};

use crate::roblox::{http, thumbnails};

const WORKER_COUNT: usize = 6;
const MAX_RETRIES: u8 = 3;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Art {
    Icon,
    Banner,
    Avatar,
    Pass,
    Url,
}

type ImageKey = (Art, u64);
type ImageJob = (ImageKey, Option<String>);
type DecodedImage = (ImageKey, Option<ColorImage>);

pub struct Images {
    textures: HashMap<ImageKey, TextureHandle>,
    requested: HashSet<ImageKey>,
    failed: HashMap<ImageKey, (Instant, u8)>,
    job_sender: Sender<ImageJob>,
    decoded_receiver: Receiver<DecodedImage>,
}

impl Images {
    pub fn new(context: &Context) -> Self {
        let (job_sender, job_queue) = channel::<ImageJob>();
        let (decoded_sender, decoded_receiver) = channel();
        let job_queue = Arc::new(Mutex::new(job_queue));

        for _ in 0..WORKER_COUNT {
            let job_queue = job_queue.clone();
            let decoded_sender = decoded_sender.clone();
            let context = context.clone();
            thread::spawn(move || worker(&job_queue, &decoded_sender, &context));
        }

        Self { textures: HashMap::new(), requested: HashSet::new(), failed: HashMap::new(), job_sender, decoded_receiver }
    }

    pub fn texture_for(&mut self, art: Art, id: u64) -> Option<&TextureHandle> {
        self.request_texture((art, id), None)
    }

    pub fn texture_for_url(&mut self, url: &str) -> Option<&TextureHandle> {
        let mut hasher = std::hash::DefaultHasher::new();
        std::hash::Hash::hash(url, &mut hasher);

        self.request_texture((Art::Url, std::hash::Hasher::finish(&hasher)), Some(url.to_string()))
    }

    fn request_texture(&mut self, key: ImageKey, url: Option<String>) -> Option<&TextureHandle> {
        if self.requested.insert(key) || self.is_retry_due(key) {
            let _ = self.job_sender.send((key, url));
        }

        self.textures.get(&key)
    }

    fn is_retry_due(&mut self, key: ImageKey) -> bool {
        let due = self.failed.get(&key).is_some_and(|(at, tries)| *tries < MAX_RETRIES && at.elapsed() > Duration::from_secs(6));
        if due {
            self.failed.entry(key).and_modify(|(at, _)| *at = Instant::now() + Duration::from_secs(3600));
        }

        due
    }

    pub fn poll(&mut self, context: &Context) {
        while let Ok((key, image)) = self.decoded_receiver.try_recv() {
            self.finish_texture(context, key, image);
        }
    }

    fn finish_texture(&mut self, context: &Context, key: ImageKey, image: Option<ColorImage>) {
        match image {
            Some(image) => {
                let texture = context.load_texture(format!("art-{key:?}"), image, TextureOptions::LINEAR);
                self.textures.insert(key, texture);
            }
            None => {
                let tries = self.failed.get(&key).map_or(0, |failure| failure.1);
                self.failed.insert(key, (Instant::now(), tries + 1));
            }
        }
    }
}

fn worker(queue: &Mutex<Receiver<ImageJob>>, sender: &Sender<DecodedImage>, context: &Context) {
    loop {
        let first = match queue.lock().unwrap().recv() {
            Ok(job) => job,
            Err(_) => return,
        };

        let mut batch = vec![first];
        batch.extend(queue.lock().unwrap().try_iter().take(29));
        let keys: Vec<ImageKey> = batch.iter().map(|entry| entry.0).collect();
        let mut urls = image_urls_for(&keys);
        urls.extend(batch.into_iter().filter_map(|(key, url)| Some((key, url?))));

        for key in keys {
            let image = urls.get(&key).and_then(|url| fetch_image(url));
            let _ = sender.send((key, image));
        }

        context.request_repaint();
    }
}

fn image_urls_for(batch: &[ImageKey]) -> HashMap<ImageKey, String> {
    let mut urls = HashMap::new();

    for art in [Art::Icon, Art::Banner, Art::Avatar, Art::Pass] {
        let ids: Vec<u64> = batch.iter().filter(|key| key.0 == art).map(|key| key.1).collect();
        if ids.is_empty() {
            continue;
        }

        let found = match art {
            Art::Icon => thumbnails::fetch_game_icons(&ids),
            Art::Banner => thumbnails::fetch_game_banners(&ids),
            Art::Avatar => thumbnails::fetch_avatars(&ids),
            _ => thumbnails::fetch_pass_icons(&ids),
        };
        urls.extend(found.unwrap_or_default().into_iter().map(|(id, url)| ((art, id), url)));
    }

    urls
}

fn fetch_image(url: &str) -> Option<ColorImage> {
    let bytes = http::get_bytes(url).ok()?;
    let decoded = image::load_from_memory(&bytes).ok()?.to_rgba8();
    let size = [decoded.width() as usize, decoded.height() as usize];

    Some(ColorImage::from_rgba_unmultiplied(size, decoded.as_raw()))
}
