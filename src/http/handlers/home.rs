use laravel::view::Html;

pub async fn show() -> Html {
    Html::raw(include_str!("../../../resources/between-us/index.html"))
}
