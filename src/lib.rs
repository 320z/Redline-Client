pub mod fx_state;
pub mod motionblur_state;
pub mod cape_flow_state;
pub mod hitbox_state;
pub mod string_state;

use mod_api::Hooks;

// Mirrors MEDIA_ENABLED / FREECAM_ENABLED in src/modules/redline.rs — keep
// both pairs in sync; scripts/build-public.sh flips them to false together.
const MEDIA_ENABLED: bool = false;
const FREECAM_ENABLED: bool = false;

/// The item tint source the bundled Show String pack names in its string
/// item model (`redline:assets/redline/resourcepacks/showstring`).
/// The block side needs no id: a block tint layer is positional, so the
/// tripwire models' `tintindex: 0` faces take layer 0 of the registration
/// in `register_block_tint_sources` below.
const SHOW_STRING_ITEM_SOURCE: &str = "redline:show_string_item";
const SHOW_STRING_ON: u32 = 0xFFFF2222;
const SHOW_STRING_OFF: u32 = 0xFFFFFFFF;
const SHOW_STRING_PACK_LOCATION: &str = "redline:assets/redline/resourcepacks/showstring";

/// The tripwire block's tint layer: the string texture turns strong red
/// while Show String is on, and draws plain white while it is off. Asked
/// on the mesher's worker threads, so it reads only the atomic.
struct ShowStringBlockTint;

impl mod_api::BlockTintSource for ShowStringBlockTint {
    fn color(
        &self,
        _state: &mod_api::BlockState,
        _metadata: &dyn mod_api::BlockMetadata,
    ) -> u32 {
        if string_state::get() {
            SHOW_STRING_ON
        } else {
            SHOW_STRING_OFF
        }
    }
}

#[derive(Default)]
struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, registrar: &mut dyn mod_api::Registrar, _: &mod_api::RegistrationContext) {
        // Mirrors KEYS in src/modules/redline.rs (name, label, default).
        for (name, label, default) in [
            ("menu", "Redline menu", "key.keyboard.right.shift"),
            ("zoom", "Redline zoom", "key.keyboard.c"),
            ("sprint", "Redline toggle sprint", "key.keyboard.r"),
            ("hitbox", "Redline hitboxes", "key.keyboard.b"),
            ("map", "Redline map", "key.keyboard.m"),
            ("wpAdd", "Redline add waypoint", "key.keyboard.n"),
            ("wpShow", "Redline show waypoints", "key.keyboard.v"),
            ("wpList", "Redline waypoints list", "key.keyboard.j"),
            ("freecam", "Redline free camera", "key.keyboard.f6"),
            ("mediaPrev", "Media previous track", "key.keyboard.f8"),
            ("mediaPlayPause", "Media play/pause", "key.keyboard.f9"),
            ("mediaNext", "Media next track", "key.keyboard.f10"),
            ("mediaStop", "Media stop", "key.keyboard.f12"),
        ] {
            let enabled = match name {
                "freecam" => FREECAM_ENABLED,
                "mediaPrev" | "mediaPlayPause" | "mediaNext" | "mediaStop" => MEDIA_ENABLED,
                _ => true,
            };
            if !enabled {
                continue;
            }
            registrar
                .register_key_mapping(mod_api::KeyRegistration::new(name, default).label(label));
        }
    }

    // Subscribe so the movement-input gate opens for the freecam-input
    // mixin; the mixin does the work, this listener leaves the event alone.
    fn movement_input(
        &self,
        _host: &dyn mod_api::ClientHost,
        _event: &mut mod_api::MovementInputEvent,
    ) {
    }

    // Subscribe so the render-hand snapshot is taken for the held mixin;
    // the mixin does the work, this listener leaves the event alone.
    fn render_hand(
        &self,
        _host: &dyn mod_api::ClientHost,
        _event: &mut mod_api::RenderHandEvent<'_, '_>,
    ) -> mod_api::Flow {
        mod_api::Flow::Continue
    }

    // Subscribe so the screen-render gate opens for the menu mixin; the
    // mixin does the work, this listener leaves the event alone.
    fn screen_render_post(
        &self,
        _host: &dyn mod_api::ClientHost,
        _event: &mut mod_api::ScreenRenderPostEvent<'_>,
    ) {
    }

    // Subscribe so the screen-background gate opens for the menu-bg
    // mixin; the mixin does the work, this listener leaves the event alone.
    fn screen_render_background(
        &self,
        _host: &dyn mod_api::ClientHost,
        _event: &mut mod_api::ScreenRenderBackgroundEvent<'_>,
    ) {
    }

    // The bundled Show String pack: a hidden, always-active top pack whose
    // models give string (item and placed tripwire) a `tintindex: 0` face
    // for the tint sources below. A player pack overriding the same model
    // files shadows it, and the tint then silently does nothing.
    fn add_pack_finders(
        &self,
        _host: mod_api::HostSide<'_>,
        event: &mut mod_api::AddPackFindersEvent<'_>,
    ) {
        if event.packs.pack_type() != mod_api::PackType::ClientResources {
            return;
        }
        let Ok(location) = mod_api::Identifier::parse(SHOW_STRING_PACK_LOCATION) else {
            return;
        };
        let mut pack = mod_api::PackRegistration::new(
            location,
            mod_api::PackType::ClientResources,
            mod_api::Text::literal("Redline Show String"),
        );
        pack.always_active = true;
        pack.hidden = true;
        pack.position = mod_api::PackPosition::Top;
        let _ = event.packs.add_pack_finders(pack);
    }

    fn register_item_tint_sources(
        &self,
        _context: &mod_api::RegistrationContext,
        event: &mut mod_api::RegisterItemTintSourcesEvent<'_>,
    ) {
        event.sources.push(SHOW_STRING_ITEM_SOURCE.into());
    }

    fn item_tint_source(
        &self,
        _host: &dyn mod_api::ClientHost,
        event: &mut mod_api::ItemTintSourceEvent<'_>,
    ) {
        if event.source == SHOW_STRING_ITEM_SOURCE {
            event.color = if string_state::get() {
                SHOW_STRING_ON
            } else {
                SHOW_STRING_OFF
            };
        }
    }

    fn register_block_tint_sources(
        &self,
        _context: &mod_api::RegistrationContext,
        event: &mut mod_api::RegisterBlockTintSourcesEvent<'_>,
    ) {
        event.sources.register(
            vec![mod_api::TintLayer::Source(std::sync::Arc::new(
                ShowStringBlockTint,
            ))],
            vec!["minecraft:tripwire".to_owned()],
        );
    }
}
