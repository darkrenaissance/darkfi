/* This file is part of DarkFi (https://dark.fi)
 *
 * Copyright (C) 2020-2026 Dyne.org foundation
 *
 * This program is free software: you can redistribute it and/or modify
 * it under the terms of the GNU Affero General Public License as
 * published by the Free Software Foundation, either version 3 of the
 * License, or (at your option) any later version.
 *
 * This program is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU Affero General Public License for more details.
 *
 * You should have received a copy of the GNU Affero General Public License
 * along with this program.  If not, see <https://www.gnu.org/licenses/>.
 */

use crate::app::locale::DEFAULT_LOCALE;
use fluent::{concurrent::FluentBundle, FluentArgs, FluentResource};
use parking_lot::RwLock;
use std::sync::Arc;

pub type I18nResource = Arc<FluentResource>;

#[derive(Clone)]
pub struct I18nBabelFish {
    bundle: Arc<RwLock<Arc<FluentBundle<I18nResource>>>>,
}

impl I18nBabelFish {
    pub fn new(src: String, lang: &str) -> Self {
        let mut langs = vec![lang.parse().unwrap()];
        if lang != DEFAULT_LOCALE {
            langs.push(DEFAULT_LOCALE.parse().unwrap());
        }

        let res = Arc::new(FluentResource::try_new(src).unwrap());
        let mut bundle = FluentBundle::new_concurrent(langs);
        bundle.add_resource(res).unwrap();
        Self { bundle: Arc::new(RwLock::new(Arc::new(bundle))) }
    }

    pub fn set(&self, other: &Self) {
        let bundle = other.bundle.read();
        *self.bundle.write() = Arc::clone(&*bundle);
    }

    pub fn tr(&self, id: &str) -> Option<String> {
        let bundle = self.bundle.read();
        let msg = bundle.get_message(id)?;
        let patt = msg.value()?;
        let mut errs = vec![];
        let res = bundle.format_pattern(&patt, None, &mut errs);
        Some(res.into_owned())
    }

    pub fn tr_with(&self, id: &str, args: &FluentArgs) -> Option<String> {
        let bundle = self.bundle.read();
        let msg = bundle.get_message(id)?;
        let patt = msg.value()?;
        let mut errs = vec![];
        let res = bundle.format_pattern(&patt, Some(args), &mut errs);
        Some(res.into_owned())
    }
}
