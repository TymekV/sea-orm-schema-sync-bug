use sea_orm::entity::prelude::*;

#[sea_orm::model]
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "episodes")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    #[sea_orm(unique_key = "movie_season_episode")]
    pub movie_id: i32,
    pub name: String,
    pub overview: String,
    #[sea_orm(unique_key = "movie_season_episode")]
    pub season_number: i32,
    #[sea_orm(unique_key = "movie_season_episode")]
    pub episode_number: i32,
}

impl ActiveModelBehavior for ActiveModel {}
