use laravel::http::File;

pub async fn show() -> File {
    File::download("resources/between-us/BetweenUs-Guide.pdf")
}
