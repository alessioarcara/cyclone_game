use bevy::prelude::*;

pub struct AssetLoaderPlugin;

#[derive(Resource, Debug, Default)]
pub struct ImageAssets {
    pub tileset: Handle<Image>
}

impl Plugin for AssetLoaderPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ImageAssets>()
            .add_systems(PreStartup, load_assets);
    }
}

fn load_assets(mut image_assets: ResMut<ImageAssets>, asset_server: Res<AssetServer>) {
    *image_assets = ImageAssets {
        tileset: asset_server.load("tileset.png")
    }
}
