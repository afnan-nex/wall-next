//! Central, immutable registry for the official social profiles.
//!
//! This is the single source of truth for profile names, handles and URLs.
//! The UI maps `platform` to a monochrome icon; the registry stores no icons.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub enum SocialPlatform {
    Github,
    Telegram,
    X,
    Instagram,
    Tiktok,
    Facebook,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SocialLink {
    pub platform: SocialPlatform,
    pub name: &'static str,
    pub subtitle: &'static str,
    pub url: &'static str,
}

pub struct SocialLinks;

impl SocialLinks {
    // Kept as `all` to match the requested registry API; the array is immutable.
    #[allow(non_upper_case_globals)]
    pub const all: [SocialLink; 1] = [SocialLink {
        platform: SocialPlatform::Github,
        name: "GitHub",
        subtitle: "@afnan-nex",
        url: "https://github.com/afnan-nex",
    }];

    #[cfg(test)]
    pub fn find(platform: SocialPlatform) -> Option<&'static SocialLink> {
        Self::all.iter().find(|link| link.platform == platform)
    }
}

#[cfg(test)]
mod tests {
    use super::{SocialLink, SocialLinks, SocialPlatform};

    fn expected() -> [(&'static str, &'static str, &'static str); 1] {
        [("GitHub", "@afnan-nex", "https://github.com/afnan-nex")]
    }

    #[test]
    fn registry_has_profiles_in_order_with_exact_data() {
        assert_eq!(SocialLinks::all.len(), 1);
        for (index, (name, subtitle, url)) in expected().into_iter().enumerate() {
            let link = SocialLinks::all[index];
            assert_eq!(link.name, name);
            assert_eq!(link.subtitle, subtitle);
            assert_eq!(link.url, url);
        }
    }

    #[test]
    fn registry_is_immutable_by_construction_and_find_is_consistent() {
        // The registry is a const array of Copy values; there is no mutable
        // global or setter. A local copy can be inspected without changing it.
        let copy: [SocialLink; 1] = SocialLinks::all;
        assert_eq!(copy, SocialLinks::all);
        for link in SocialLinks::all {
            assert_eq!(SocialLinks::find(link.platform), Some(&link));
        }
    }

    #[test]
    fn profile_urls_are_unique() {
        let mut urls = SocialLinks::all.map(|link| link.url);
        urls.sort_unstable();
        for pair in urls.windows(2) {
            assert_ne!(pair[0], pair[1]);
        }
    }

    #[test]
    fn every_profile_url_passes_the_external_link_guard() {
        for link in SocialLinks::all {
            assert!(wallnext_core::build::safe_link(link.url), "{}", link.url);
        }
    }

    #[test]
    fn github_profile_url_is_preserved_exactly() {
        let link = SocialLinks::find(SocialPlatform::Github).expect("github");
        assert_eq!(link.url, "https://github.com/afnan-nex");
    }
}
