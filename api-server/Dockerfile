# Build from the repository root so shared/proto is in the build context:
#   docker build -f api-server/Dockerfile .

# Build Stage
FROM mcr.microsoft.com/dotnet/sdk:8.0 AS build
WORKDIR /src

# Restore first so the package layer is cached between source changes
COPY api-server/AetherLens.Api.csproj api-server/
RUN dotnet restore api-server/AetherLens.Api.csproj

COPY shared ./shared
COPY api-server ./api-server
RUN dotnet publish api-server/AetherLens.Api.csproj -c Release -o /app/publish --no-restore /p:UseAppHost=false

# Runtime Stage
FROM mcr.microsoft.com/dotnet/aspnet:8.0
WORKDIR /app
COPY --from=build /app/publish .

ENV ASPNETCORE_URLS=http://+:5000
ENV ConnectionStrings__LocalDb="Data Source=aether.db"
EXPOSE 5000

ENTRYPOINT ["dotnet", "AetherLens.Api.dll"]
