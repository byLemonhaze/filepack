use super::*;

#[derive(Boilerplate)]
pub(crate) struct HomeHtml {
  pub(crate) packages: Vec<PackageSummary>,
}

#[derive(Eq, Ord, PartialEq, PartialOrd)]
enum Section {
  Media(MediaType),
  None,
}

impl Display for Section {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    match self {
      Self::Media(MediaType::Audio) => write!(f, "Audio"),
      Self::Media(MediaType::Image) => write!(f, "Image"),
      Self::Media(MediaType::Text) => write!(f, "Text"),
      Self::Media(MediaType::Video) => write!(f, "Video"),
      Self::Media(MediaType::Web) => write!(f, "Web"),
      Self::None => write!(f, "Other"),
    }
  }
}

struct Package<'a> {
  artwork: bool,
  creator: Option<&'a str>,
  fingerprint: Fingerprint,
  number: u64,
  title: Option<&'a str>,
  totals: &'a Totals,
  year: Option<i64>,
}

impl HomeHtml {
  fn sections(&self) -> BTreeMap<Section, Vec<Package<'_>>> {
    let mut sections = BTreeMap::<Section, Vec<Package>>::new();

    for summary in &self.packages {
      let section = summary
        .metadata
        .as_ref()
        .and_then(|metadata| metadata.media.as_ref())
        .map_or(Section::None, |media| Section::Media(media.ty()));

      sections.entry(section).or_default().push(Package {
        artwork: summary
          .metadata
          .as_ref()
          .is_some_and(|metadata| metadata.artwork.is_some()),
        creator: summary
          .metadata
          .as_ref()
          .and_then(|metadata| metadata.creator.as_deref()),
        fingerprint: summary.fingerprint,
        number: summary.number,
        title: summary
          .metadata
          .as_ref()
          .and_then(|metadata| metadata.title.as_deref()),
        totals: &summary.totals,
        year: summary
          .metadata
          .as_ref()
          .and_then(|metadata| metadata.time.as_ref())
          .map(Time::year),
      });
    }

    sections
  }
}

impl Page for HomeHtml {
  fn class(&self) -> Option<&'static str> {
    Some("catalogue")
  }

  fn script(&self) -> Option<&'static str> {
    Some("/static/home.js")
  }

  fn stylesheet(&self) -> Option<&'static str> {
    Some("/static/home.css")
  }

  fn title(&self) -> String {
    "Filepack".into()
  }
}

#[cfg(test)]
mod tests {
  use {super::*, pretty_assertions::assert_eq};

  #[test]
  fn empty() {
    assert_eq!(
      HomeHtml {
        packages: Vec::new()
      }
      .to_string(),
      unindent(
        "
          <header class=catalogue-heading>
            <h1>Field Catalogue</h1>
          </header>
          <p>No packages yet. Upload one with <code>filepack upload</code>.</p>
        ",
      ),
    );
  }

  #[test]
  fn sections() {
    let fingerprint = Fingerprint::EXAMPLE.parse::<Fingerprint>().unwrap();

    let audio = Metadata {
      artwork: Some(Image::test("foo.png")),
      creator: Some("foo".parse().unwrap()),
      media: Some(Media::Audio { items: Vec::new() }),
      title: Some("bar".parse().unwrap()),
      ..default()
    };

    let web = Metadata {
      media: Some(Media::Web),
      title: Some("baz".parse().unwrap()),
      ..default()
    };

    assert_eq!(
      HomeHtml {
        packages: vec![
          PackageSummary {
            fingerprint,
            metadata: None,
            number: 0,
            totals: Totals::default(),
          },
          PackageSummary {
            fingerprint,
            metadata: Some(web),
            number: 1,
            totals: Totals::default(),
          },
          PackageSummary {
            fingerprint,
            metadata: Some(audio),
            number: 2,
            totals: Totals::default(),
          },
        ],
      }
      .to_string(),
      unindent(&format!(
        "
          <header class=catalogue-heading>
            <h1>Field Catalogue</h1>
          </header>
          <div class=drawer-tabs role=group aria-label='Filter packages by media type' hidden>
            <button type=button data-category='' aria-pressed=true>All Types <span>3</span></button>
            <button type=button data-category='Audio' aria-pressed=false>Audio <span>1</span></button>
            <button type=button data-category='Web' aria-pressed=false>Web <span>1</span></button>
            <button type=button data-category='Other' aria-pressed=false>Other <span>1</span></button>
          </div>
          <section class='catalogue-drawer collection-drawer' aria-labelledby=drawer-label>
            <header class=drawer-rail>
              <h2 class=inset-label id=drawer-label>General Collection</h2>
              <span id=drawer-count role=status>3 packages</span>
            </header>
            <ul class=file-cards role=list>
              <li data-category='Audio'>
                <a class=file-card href=/package/2>
                  <span class=card-code>
                    <span>Package 2</span>
                    <span class=kind>Audio</span>
                  </span>
                  <span class=card-body>
                    <span class=art-mount aria-hidden=true>
                      <img alt='' loading=lazy src=/artwork/{fingerprint}/thumbnail>
                    </span>
                    <span class=card-label>
                      <strong>bar</strong>
                      <span class=creator>foo</span>
                    </span>
                  </span>
                  <span class=card-footer>
                    <span>0 files</span>
                    <span class=size>0 B</span>
                    <span aria-hidden=true>↗</span>
                  </span>
                </a>
              </li>
              <li data-category='Web'>
                <a class=file-card href=/package/1>
                  <span class=card-code>
                    <span>Package 1</span>
                    <span class=kind>Web</span>
                  </span>
                  <span class=card-body>
                    <span class=art-mount aria-hidden=true>
                    </span>
                    <span class=card-label>
                      <strong>baz</strong>
                    </span>
                  </span>
                  <span class=card-footer>
                    <span>0 files</span>
                    <span class=size>0 B</span>
                    <span aria-hidden=true>↗</span>
                  </span>
                </a>
              </li>
              <li data-category='Other'>
                <a class=file-card href=/package/0>
                  <span class=card-code>
                    <span>Package 0</span>
                    <span class=kind>Other</span>
                  </span>
                  <span class=card-body>
                    <span class=art-mount aria-hidden=true>
                    </span>
                    <span class=card-label>
                      <strong>Untitled package</strong>
                    </span>
                  </span>
                  <span class=card-footer>
                    <span>0 files</span>
                    <span class=size>0 B</span>
                    <span aria-hidden=true>↗</span>
                  </span>
                </a>
              </li>
            </ul>
            <div class=drawer-bottom aria-hidden=true><span></span></div>
          </section>
        ",
        fingerprint = Fingerprint::EXAMPLE,
      )),
    );
  }
}
