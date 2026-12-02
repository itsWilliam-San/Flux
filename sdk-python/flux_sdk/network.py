from typing import Any

from pydantic import BaseModel, ConfigDict, Field


class PipeDTO(BaseModel):
    Material: str
    Length: float = Field(gt=0.0, description="Comprimento deve ser maior que 0 metros")
    Slope: float
    Diameter: float = Field(
        gt=0.0, description="Diametro não pode ser um valor igual a 0"
    )


class PrimaryDTO(BaseModel):
    ID: str
    TerrainLevel: float
    InvertLevel: float
    Depth: float = Field(
        ge=0.0, description="Não é possivel ter profundidade negativa."
    )
    UpstreamManholes: list[str] | None = None
    DownstreamConnection: tuple[str, str] | None = None
    psets: dict[str, dict[str, Any]] | None = None


class IntermediateDTO(BaseModel):
    ID: str
    TerrainLevel: float
    InvertLevel: float
    Depth: float = Field(
        ge=0.0, description="Não é possivel ter profundidade negativa."
    )


class ConnectionDTO(BaseModel):
    kind: str
    InvertLevel: float


class Segment(BaseModel):
    ID: str
    Connection: ConnectionDTO | None = Field(default=None)
    Pipe: PipeDTO
    Intermediates: list[str] | None = None
    IntermediateDistance: float | None = None


class System(BaseModel):
    Primary: list[PrimaryDTO]
    Intermediates: list[IntermediateDTO] | None = Field(default=None)
    Segments: list[Segment]
