use bevy::prelude::*;

pub struct AssetLoaderPlugin;

#[derive(Resource, Debug, Default)]
pub struct ImageAssets {
    pub tileset: Handle<Image>,
    pub tileset_layout: Handle<TextureAtlasLayout>,
    pub knight: Handle<Image>,
    pub knight_layout: Handle<TextureAtlasLayout>,
    pub sword: Handle<Image>,
}

impl Plugin for AssetLoaderPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ImageAssets>()
            .add_systems(PreStartup, load_assets);
    }
}

fn load_assets(
    mut image_assets: ResMut<ImageAssets>,
    asset_server: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    *image_assets = ImageAssets {
        // 512x256 sheet of 16px tiles.
        tileset: asset_server.load("dungeon_tileset.png"),
        tileset_layout: layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(16),
            32,
            16,
            None,
            None,
        )),
        // 64x56 sheet: row 0 is the idle animation, row 1 the run animation.
        knight: asset_server.load("knight_m_anim.png"),
        knight_layout: layouts.add(TextureAtlasLayout::from_grid(
            UVec2::new(16, 28),
            4,
            2,
            None,
            None,
        )),
        sword: asset_server.load("weapon_sword_wooden.png"),
    }
}
