$tmdbKey = "9812795bad9a5c174ab9529db99c3079"
$series = @(
  @{ title = "Rick y Morty"; tmdb = 60625; registered = @(9) },
  @{ title = "Gravity Falls"; tmdb = 40075; registered = @(1, 2) },
  @{ title = "Peaky Blinders"; tmdb = 60574; registered = @(1) },
  @{ title = "Malcolm el de en Medio"; tmdb = 2004; registered = @(1) },
  @{ title = "Game of Thrones"; tmdb = 1399; registered = @(1, 2, 3, 4, 5, 6, 7, 8) },
  @{ title = "Reacher"; tmdb = 108978; registered = @(1, 2, 3, 4) },
  @{ title = "Konosuba"; tmdb = 65844; registered = @(1, 2, 3) },
  @{ title = "9-1-1"; tmdb = 75219; registered = @(1, 2) },
  @{ title = "Goblin Slayer"; tmdb = 82591; registered = @(1, 2) },
  @{ title = "DanMachi"; tmdb = 62745; registered = @(1) },
  @{ title = "SPY x FAMILY"; tmdb = 120089; registered = @(3) },
  @{ title = "Frieren"; tmdb = 209867; registered = @(1) },
  @{ title = "The Umbrella Academy"; tmdb = 75006; registered = @(3, 4) },
  @{ title = "Padre de Familia"; tmdb = 1434; registered = @(1, 2) },
  @{ title = "Chainsaw Man"; tmdb = 114410; registered = @(1) },
  @{ title = "Los Caballeros del Zodiaco"; tmdb = 42444; registered = @(1) },
  @{ title = "Bajoterra"; tmdb = 46994; registered = @(1) },
  @{ title = "Linternas"; tmdb = 95350; registered = @(1) },
  @{ title = "Tsukimichi"; tmdb = 111819; registered = @(1) },
  @{ title = "La Ley de los Audaces"; tmdb = 37680; registered = @(1) },
  @{ title = "Attack on Titan"; tmdb = 1429; registered = @(1) },
  @{ title = "GET JIRO"; tmdb = 231801; registered = @(1) },
  @{ title = "Bleach"; tmdb = 30984; registered = @(1) },
  @{ title = "The Brilliant Healer's New Life in the Shadows"; tmdb = 276253; registered = @(1) }
)

$rows = @()
foreach ($s in $series) {
  $tv = Invoke-RestMethod "https://api.themoviedb.org/3/tv/$($s.tmdb)?api_key=$tmdbKey&language=es-MX"
  $realSeasons = @($tv.seasons | Where-Object { $_.season_number -gt 0 })
  $missing = @($realSeasons | Where-Object { $s.registered -notcontains $_.season_number } | ForEach-Object { $_.season_number })
  $lamovie = "-"
  if ($missing.Count -gt 0) {
    $q = [uri]::EscapeDataString($s.title)
    $search = Invoke-RestMethod "https://lamovie.org/wp-api/v1/search?filter=%5B%5D&postType=any&q=$q&postsPerPage=10"
    $post = $search.data.posts | Where-Object { $_.type -match 'animes|tvshows|series|tv' } | Select-Object -First 1
    if (-not $post) {
      $lamovie = "no"
    } else {
      $ok = 0
      foreach ($m in $missing) {
        $eps = Invoke-RestMethod "https://lamovie.org/wp-api/v1/single/episodes/list?_id=$($post._id)&season=$m&page=1&postsPerPage=50"
        if (@($eps.data.posts).Count -gt 0) { $ok++ }
      }
      $lamovie = "$ok/$($missing.Count)"
    }
  }
  $rows += [pscustomobject]@{
    Serie     = $s.title
    TMDB      = $s.tmdb
    Temporadas = $realSeasons.Count
    Registradas = ($s.registered -join ',')
    Faltan    = ($missing -join ',')
    Lamovie   = $lamovie
  }
}
$rows | Where-Object { $_.Faltan } | Select-Object Serie, Faltan, Lamovie | Format-Table -AutoSize
