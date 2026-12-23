import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/core/utils/result_type.dart';
import 'package:karbeat/src/rust/api/cache.dart' as cache_api;

/// Measures and clears the app's cache folder.
class CacheService {
  Future<Result<cache_api.UiCacheUsage>> usage() =>
      attemptAsync(cache_api.appCacheUsage);

  /// Deletes what no running app uses and returns what is left.
  Future<Result<cache_api.UiCacheUsage>> clear() =>
      attemptAsync(cache_api.clearAppCache);
}

final cacheServiceProvider = Provider<CacheService>((ref) => CacheService());

/// Measured again each time it is first watched, since the cache grows while
/// the app runs.
final cacheUsageProvider =
    FutureProvider.autoDispose<Result<cache_api.UiCacheUsage>>(
      (ref) => ref.watch(cacheServiceProvider).usage(),
    );
